use aequitas::Quantity;
use alloc::borrow::Cow;
use athena_core::ConvergencePolicy;
use eunomia::RealField;
use horae::{
    subcycling::{SubcycleError, SubcyclePlan},
    time::{Instant, StepSize},
};

use crate::{InterfaceBase, PairModel, Partition, Relaxation, RelaxationError, Transfer};

use super::{
    CouplingError, CouplingReport, InterfaceSample, PairConstructionError, PairIterationState,
    PairObserver, PairWorkspace,
    metrics::pair_metrics,
    window::WindowSchedule,
    workspace::{PairBuffers, validate_dimension, validate_transfer},
};

#[expect(
    type_alias_bounds,
    reason = "the alias names partition associated types, so the model bound is part of the definition"
)]
type ModelWorkspace<M, T>
where
    M: PairModel<T>,
= PairWorkspace<
    T,
    <M::First as Partition<T>>::InputDim,
    <M::First as Partition<T>>::OutputDim,
    <M::Second as Partition<T>>::InputDim,
    <M::Second as Partition<T>>::OutputDim,
>;

#[expect(
    type_alias_bounds,
    reason = "the alias names partition associated types, so the model bound is part of the definition"
)]
type ModelBuffers<'a, M, T>
where
    M: PairModel<T>,
= PairBuffers<
    'a,
    T,
    <M::First as Partition<T>>::InputDim,
    <M::First as Partition<T>>::OutputDim,
    <M::Second as Partition<T>>::InputDim,
    <M::Second as Partition<T>>::OutputDim,
>;

#[expect(
    type_alias_bounds,
    reason = "the alias names partition associated types, so the model bound is part of the definition"
)]
type ModelError<M, T>
where
    M: PairModel<T>,
= CouplingError<T, <M::First as Partition<T>>::Error, <M::Second as Partition<T>>::Error>;

/// Transactional synchronous Jacobi coupling of two partitions.
///
/// The model and scalar parameters are statically dispatched. The two const
/// parameters determine each partition's number of substeps per coupling
/// window. Each incoming interface is a distinct quantity: the pair converges
/// only when both meet their own Athena policy.
pub struct PartitionedPair<M, T, const FIRST_SUBSTEPS: usize, const SECOND_SUBSTEPS: usize>
where
    T: Clone,
    M: PairModel<T>,
{
    model: M,
    workspace: ModelWorkspace<M, T>,
}

impl<M, T, const FIRST_SUBSTEPS: usize, const SECOND_SUBSTEPS: usize>
    PartitionedPair<M, T, FIRST_SUBSTEPS, SECOND_SUBSTEPS>
where
    T: RealField,
    M: PairModel<T>,
{
    /// Construct a statically routed coupling pair.
    ///
    /// Workspace compatibility with `model` is checked before a window is
    /// evaluated. This lets a workspace be reused with a compatible model
    /// while reporting an incompatible one as a typed coupling failure.
    ///
    /// # Errors
    ///
    /// Returns a subcycle validation failure for either zero or unrepresentable
    /// const ratio.
    pub fn new(model: M, workspace: ModelWorkspace<M, T>) -> Result<Self, SubcycleError> {
        SubcyclePlan::<FIRST_SUBSTEPS>::new()?;
        SubcyclePlan::<SECOND_SUBSTEPS>::new()?;
        Ok(Self { model, workspace })
    }

    /// Allocate a validated workspace and construct the pair.
    ///
    /// # Errors
    ///
    /// Returns either a workspace-dimension or subcycle-policy failure.
    pub fn for_model(model: M) -> Result<Self, PairConstructionError> {
        let workspace =
            PairWorkspace::for_model(&model).map_err(PairConstructionError::Workspace)?;
        Self::new(model, workspace).map_err(PairConstructionError::Subcycle)
    }

    /// Borrow the pair model.
    #[must_use]
    pub const fn model(&self) -> &M {
        &self.model
    }

    /// Mutably borrow the pair model.
    #[must_use]
    pub const fn model_mut(&mut self) -> &mut M {
        &mut self.model
    }

    /// Advance one coupling window transactionally.
    ///
    /// Before every fixed-point evaluation, restore both partition checkpoints
    /// and reset the work buffers from the caller's window-start states.
    ///
    /// `policies[0]` judges the first partition's incoming interface and
    /// `policies[1]` judges the second. Their iteration budgets and check
    /// intervals must match; their tolerances may differ. The four caller
    /// slices are committed together only after both unrelaxed interface
    /// defects meet their own policies. Every error leaves all four slices
    /// unchanged. The pair model may retain state from the last attempted
    /// evaluation; partition checkpoints guarantee repeatable iterations, not
    /// rollback after the call returns.
    ///
    /// Both partitions span the same rounded endpoint. Substep durations
    /// are differences of consecutive representable instants, not repeated
    /// nominal durations. If adjacent boundaries round to the same instant,
    /// the solve returns a time-resolution error rather than a zero step.
    ///
    /// Every valid call begins a new relaxation window after slice validation.
    /// Stateful relaxation policies retain history only between iterations of
    /// that window.
    ///
    /// # Errors
    ///
    /// Returns exact dimension, time, subcycle, partition, transfer,
    /// relaxation, non-finite, schedule, or convergence-budget failures.
    #[expect(
        clippy::too_many_arguments,
        reason = "the transactional boundary keeps four caller-owned slices, typed time, both policies, and the observer explicit"
    )]
    pub fn solve_window<O>(
        &mut self,
        start: Instant<T>,
        window: StepSize<T>,
        first_state: &mut [T],
        second_state: &mut [T],
        first_input: &mut [Quantity<T, <M::First as Partition<T>>::InputDim>],
        second_input: &mut [Quantity<T, <M::Second as Partition<T>>::InputDim>],
        policies: [&ConvergencePolicy<T>; 2],
        observer: &mut O,
    ) -> Result<CouplingReport<T>, ModelError<M, T>>
    where
        O: PairObserver<T>,
    {
        let schedule = shared_schedule(policies).map_err(policy_schedule_error)?;
        let mut buffers = self.workspace.buffers_for_model(&self.model)?;
        validate_inputs(
            &buffers,
            first_state,
            second_state,
            first_input,
            second_input,
        )?;
        write_inputs(
            buffers.first_guess,
            buffers.second_guess,
            first_input,
            second_input,
        );
        self.model.relaxation_mut().begin_window();
        let first_checkpoint = self.model.first().checkpoint();
        let second_checkpoint = self.model.second().checkpoint();
        let mut schedules = None;

        for iteration in 1..=schedule.max_iterations() {
            advance_and_export::<M, T, FIRST_SUBSTEPS, SECOND_SUBSTEPS>(
                &mut self.model,
                &mut buffers,
                &mut schedules,
                (start, window),
                [first_state, second_state],
                &first_checkpoint,
                &second_checkpoint,
            )?;
            let second_candidate = checked_transfer(
                self.model.first_to_second(),
                buffers.first_output,
                buffers.second_transfer,
                "first-to-second transfer destination",
                "first-to-second transfer result",
            )?;
            let first_candidate = checked_transfer(
                self.model.second_to_first(),
                buffers.second_output,
                buffers.first_transfer,
                "second-to-first transfer destination",
                "second-to-first transfer result",
            )?;
            let [
                (first_residual, first_candidate_norm),
                (second_residual, second_candidate_norm),
            ] = pair_metrics(
                buffers.first_guess,
                &first_candidate,
                buffers.second_guess,
                &second_candidate,
            )
            .ok_or(CouplingError::NonFiniteMetric)?;
            let first =
                InterfaceSample::new(first_residual, policies[0].threshold(first_candidate_norm));
            let second = InterfaceSample::new(
                second_residual,
                policies[1].threshold(second_candidate_norm),
            );

            if schedule.should_check(iteration) {
                observer.observe(PairIterationState::new(iteration, first, second));
                if first.residual_norm <= first.threshold
                    && second.residual_norm <= second.threshold
                {
                    first_state.copy_from_slice(buffers.first_work);
                    second_state.copy_from_slice(buffers.second_work);
                    first_input.copy_from_slice(&first_candidate);
                    second_input.copy_from_slice(&second_candidate);
                    return Ok(CouplingReport::new(
                        iteration,
                        first,
                        second,
                        FIRST_SUBSTEPS,
                        SECOND_SUBSTEPS,
                    ));
                }
            }

            if iteration == schedule.max_iterations() {
                return Err(CouplingError::NotConverged {
                    iterations: iteration,
                    first,
                    second,
                });
            }

            project_relaxation(
                self.model.relaxation_mut(),
                buffers.relax_scratch,
                buffers.first_guess,
                &first_candidate,
                buffers.second_guess,
                &second_candidate,
            )
            .map_err(CouplingError::Relaxation)?;
        }

        unreachable!("invariant: Athena requires a positive iteration budget")
    }

    /// Consume the coupling and return its model and reusable workspace.
    #[must_use]
    pub fn into_parts(self) -> (M, ModelWorkspace<M, T>) {
        (self.model, self.workspace)
    }
}

fn policy_schedule_error<T, FirstError, SecondError>(
    schedule: [usize; 4],
) -> CouplingError<T, FirstError, SecondError> {
    CouplingError::PolicySchedule {
        first_iterations: schedule[0],
        second_iterations: schedule[1],
        first_interval: schedule[2],
        second_interval: schedule[3],
    }
}

fn shared_schedule<T: RealField>(
    policies: [&ConvergencePolicy<T>; 2],
) -> Result<&ConvergencePolicy<T>, [usize; 4]> {
    let [first, second] = policies;
    if first.max_iterations() == second.max_iterations()
        && first.check_interval() == second.check_interval()
    {
        Ok(first)
    } else {
        Err([
            first.max_iterations(),
            second.max_iterations(),
            first.check_interval(),
            second.check_interval(),
        ])
    }
}

fn validate_inputs<T, FirstIn, FirstOut, SecondIn, SecondOut, FirstError, SecondError>(
    buffers: &PairBuffers<'_, T, FirstIn, FirstOut, SecondIn, SecondOut>,
    first_state: &[T],
    second_state: &[T],
    first_input: &[Quantity<T, FirstIn>],
    second_input: &[Quantity<T, SecondIn>],
) -> Result<(), CouplingError<T, FirstError, SecondError>> {
    for (role, expected, actual) in [
        ("first state", buffers.first_work.len(), first_state.len()),
        (
            "second state",
            buffers.second_work.len(),
            second_state.len(),
        ),
        ("first input", buffers.first_guess.len(), first_input.len()),
        (
            "second input",
            buffers.second_guess.len(),
            second_input.len(),
        ),
    ] {
        validate_dimension(role, expected, actual)?;
    }
    Ok(())
}

fn write_inputs<T, FirstIn, SecondIn>(
    first_guess: &mut [Quantity<T, FirstIn>],
    second_guess: &mut [Quantity<T, SecondIn>],
    first_input: &[Quantity<T, FirstIn>],
    second_input: &[Quantity<T, SecondIn>],
) where
    T: Copy,
{
    first_guess.copy_from_slice(first_input);
    second_guess.copy_from_slice(second_input);
}

fn advance_and_export<M, T, const FIRST_SUBSTEPS: usize, const SECOND_SUBSTEPS: usize>(
    model: &mut M,
    buffers: &mut ModelBuffers<'_, M, T>,
    schedules: &mut Option<(
        WindowSchedule<T, FIRST_SUBSTEPS>,
        WindowSchedule<T, SECOND_SUBSTEPS>,
    )>,
    (start, window): (Instant<T>, StepSize<T>),
    [first_initial, second_initial]: [&[T]; 2],
    first_checkpoint: &<M::First as Partition<T>>::Checkpoint,
    second_checkpoint: &<M::Second as Partition<T>>::Checkpoint,
) -> Result<(), ModelError<M, T>>
where
    T: RealField,
    M: PairModel<T>,
{
    model.first_mut().restore(first_checkpoint);
    model.second_mut().restore(second_checkpoint);
    buffers.first_work.copy_from_slice(first_initial);
    buffers.second_work.copy_from_slice(second_initial);
    if let Some((first_schedule, second_schedule)) = schedules {
        first_schedule
            .replay(
                model.first_mut(),
                start,
                buffers.first_work,
                buffers.first_guess,
            )
            .map_err(|error| error.into_coupling(CouplingError::First))?;
        second_schedule
            .replay(
                model.second_mut(),
                start,
                buffers.second_work,
                buffers.second_guess,
            )
            .map_err(|error| error.into_coupling(CouplingError::Second))?;
    } else {
        let endpoint = start.advance(window);
        let first_schedule = WindowSchedule::prepare(
            model.first_mut(),
            start,
            window,
            endpoint,
            buffers.first_work,
            buffers.first_guess,
        )
        .map_err(|error| error.into_coupling(CouplingError::First))?;
        let second_schedule = WindowSchedule::prepare(
            model.second_mut(),
            start,
            window,
            endpoint,
            buffers.second_work,
            buffers.second_guess,
        )
        .map_err(|error| error.into_coupling(CouplingError::Second))?;
        *schedules = Some((first_schedule, second_schedule));
    }
    model
        .first()
        .export(buffers.first_work, buffers.first_output)
        .map_err(CouplingError::First)?;
    model
        .second()
        .export(buffers.second_work, buffers.second_output)
        .map_err(CouplingError::Second)
}

fn project_relaxation<T, R, SFirst, SSecond>(
    relaxation: &mut R,
    scratch: &mut [T],
    first_current: &mut [SFirst],
    first_candidate: &[SFirst],
    second_current: &mut [SSecond],
    second_candidate: &[SSecond],
) -> Result<(), RelaxationError>
where
    R: Relaxation<T>,
    SFirst: InterfaceBase<Scalar = T>,
    SSecond: InterfaceBase<Scalar = T>,
{
    let first_len = first_current.len();
    let (first_raw, rest) = scratch.split_at_mut(first_len);
    let (first_candidate_raw, rest) = rest.split_at_mut(first_len);
    let (second_raw, second_candidate_raw) = rest.split_at_mut(second_current.len());
    copy_bases(first_current, first_raw);
    copy_bases(first_candidate, first_candidate_raw);
    copy_bases(second_current, second_raw);
    copy_bases(second_candidate, second_candidate_raw);
    relaxation.update_pair(
        first_raw,
        first_candidate_raw,
        second_raw,
        second_candidate_raw,
    )?;
    write_bases(first_raw, first_current);
    write_bases(second_raw, second_current);
    Ok(())
}

fn copy_bases<S: InterfaceBase>(source: &[S], destination: &mut [S::Scalar]) {
    for (slot, sample) in destination.iter_mut().zip(source) {
        *slot = sample.load_base();
    }
}

fn write_bases<S: InterfaceBase>(source: &[S::Scalar], destination: &mut [S]) {
    for (slot, value) in destination.iter_mut().zip(source) {
        slot.store_base(*value);
    }
}

type CheckedTransfer<'a, T, D, FirstError, SecondError> =
    Result<Cow<'a, [Quantity<T, D>]>, CouplingError<T, FirstError, SecondError>>;

fn checked_transfer<'a, T, DIn, DOut, FirstError, SecondError, P>(
    policy: &P,
    source: &'a [Quantity<T, DIn>],
    scratch: &'a mut [Quantity<T, DOut>],
    destination_role: &'static str,
    result_role: &'static str,
) -> CheckedTransfer<'a, T, DOut, FirstError, SecondError>
where
    T: Clone,
    P: Transfer<T, DIn, DOut>,
{
    let destination_len = scratch.len();
    validate_transfer(destination_role, policy, source.len(), destination_len)?;
    let result = policy
        .transfer(source, scratch)
        .map_err(CouplingError::Transfer)?;
    validate_dimension(result_role, destination_len, result.len())?;
    Ok(result)
}
