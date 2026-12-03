use alloc::borrow::Cow;
use athena_core::{ConvergencePolicy, IterationObserver, IterationState};
use eunomia::RealField;
use horae::{
    subcycling::{SubcycleError, SubcyclePlan},
    time::{Instant, StepSize, TimeError},
};

use crate::{PairModel, Partition, Relaxation, Substep, Transfer};

use super::{
    CouplingError, CouplingReport, PairConstructionError, PairWorkspace,
    metrics::pair_metrics,
    workspace::{PartitionBuffers, validate_dimension, validate_transfer},
};

/// Transactional synchronous Jacobi coupling of two partitions.
///
/// The model and scalar parameters are statically dispatched. The two const
/// parameters determine each partition's number of substeps per coupling
/// window.
pub struct PartitionedPair<M, T, const FIRST_SUBSTEPS: usize, const SECOND_SUBSTEPS: usize> {
    model: M,
    workspace: PairWorkspace<T>,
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
    pub fn new(model: M, workspace: PairWorkspace<T>) -> Result<Self, SubcycleError> {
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
    /// The four caller slices are committed together only after the raw
    /// fixed-point defect meets `policy`. Every error leaves all four slices
    /// unchanged. The pair model may retain state from the last attempted
    /// evaluation; partition checkpoints guarantee repeatable iterations, not
    /// rollback after the call returns.
    ///
    /// Every valid call begins a new relaxation window after slice validation.
    /// Stateful relaxation policies retain history only between iterations of
    /// that window.
    ///
    /// # Errors
    ///
    /// Returns exact dimension, time, subcycle, partition, transfer,
    /// relaxation, non-finite, or convergence-budget failures.
    #[expect(
        clippy::too_many_arguments,
        reason = "the transactional boundary keeps four caller-owned slices, typed time, policy, and observer explicit"
    )]
    #[expect(
        clippy::type_complexity,
        reason = "the public error preserves both partition-specific failure types without an architectural alias"
    )]
    pub fn solve_window<O>(
        &mut self,
        start: Instant<T>,
        window: StepSize<T>,
        first_state: &mut [T],
        second_state: &mut [T],
        first_input: &mut [T],
        second_input: &mut [T],
        policy: &ConvergencePolicy<T>,
        observer: &mut O,
    ) -> Result<
        CouplingReport<T>,
        CouplingError<T, <M::First as Partition<T>>::Error, <M::Second as Partition<T>>::Error>,
    >
    where
        O: IterationObserver<T>,
    {
        self.workspace.validate_for_model(&self.model)?;
        let mut buffers = self.workspace.buffers();
        Self::prepare_inputs(
            &mut buffers,
            first_state,
            second_state,
            first_input,
            second_input,
        )?;
        self.model.relaxation_mut().begin_window();
        let first_checkpoint = self.model.first().checkpoint();
        let second_checkpoint = self.model.second().checkpoint();

        for iteration in 1..=policy.max_iterations() {
            Self::advance_and_export(
                &mut self.model,
                &mut buffers,
                start,
                window,
                [first_state, second_state],
                &first_checkpoint,
                &second_checkpoint,
            )?;
            let [first, second] = &mut buffers;
            let second_candidate = checked_transfer(
                self.model.first_to_second(),
                first.output,
                second.transfer,
                "first-to-second transfer destination",
                "first-to-second transfer result",
            )?;
            let first_candidate = checked_transfer(
                self.model.second_to_first(),
                second.output,
                first.transfer,
                "second-to-first transfer destination",
                "second-to-first transfer result",
            )?;
            let (residual_norm, candidate_norm) = pair_metrics(
                first.guess,
                &first_candidate,
                second.guess,
                &second_candidate,
            )
            .ok_or(CouplingError::NonFiniteMetric)?;
            let threshold = policy.threshold(candidate_norm);

            if policy.should_check(iteration) {
                observer.observe(IterationState::new(iteration, residual_norm, threshold));
                if residual_norm <= threshold {
                    first_state.copy_from_slice(first.work);
                    second_state.copy_from_slice(second.work);
                    first_input.copy_from_slice(&first_candidate);
                    second_input.copy_from_slice(&second_candidate);
                    return Ok(CouplingReport::new(
                        iteration,
                        residual_norm,
                        threshold,
                        FIRST_SUBSTEPS,
                        SECOND_SUBSTEPS,
                    ));
                }
            }

            if iteration == policy.max_iterations() {
                return Err(CouplingError::NotConverged {
                    iterations: iteration,
                    residual_norm,
                    threshold,
                });
            }

            self.model
                .relaxation_mut()
                .update_pair(
                    first.guess,
                    &first_candidate,
                    second.guess,
                    &second_candidate,
                )
                .map_err(CouplingError::Relaxation)?;
        }

        unreachable!("invariant: Athena requires a positive iteration budget")
    }

    #[expect(
        clippy::type_complexity,
        reason = "the internal result preserves both partition failures for the public boundary"
    )]
    fn prepare_inputs(
        [first, second]: &mut [PartitionBuffers<'_, T>; 2],
        first_state: &[T],
        second_state: &[T],
        first_input: &[T],
        second_input: &[T],
    ) -> Result<
        (),
        CouplingError<T, <M::First as Partition<T>>::Error, <M::Second as Partition<T>>::Error>,
    > {
        for (role, expected, actual) in [
            ("first state", first.work.len(), first_state.len()),
            ("second state", second.work.len(), second_state.len()),
            ("first input", first.guess.len(), first_input.len()),
            ("second input", second.guess.len(), second_input.len()),
        ] {
            validate_dimension(role, expected, actual)?;
        }
        first.guess.copy_from_slice(first_input);
        second.guess.copy_from_slice(second_input);
        Ok(())
    }

    #[expect(
        clippy::type_complexity,
        reason = "the internal result preserves both partition failures for the public boundary"
    )]
    fn advance_and_export(
        model: &mut M,
        [first, second]: &mut [PartitionBuffers<'_, T>; 2],
        start: Instant<T>,
        window: StepSize<T>,
        [first_initial, second_initial]: [&[T]; 2],
        first_checkpoint: &<M::First as Partition<T>>::Checkpoint,
        second_checkpoint: &<M::Second as Partition<T>>::Checkpoint,
    ) -> Result<
        (),
        CouplingError<T, <M::First as Partition<T>>::Error, <M::Second as Partition<T>>::Error>,
    > {
        model.first_mut().restore(first_checkpoint);
        model.second_mut().restore(second_checkpoint);
        first.work.copy_from_slice(first_initial);
        second.work.copy_from_slice(second_initial);
        advance_window::<T, _, FIRST_SUBSTEPS>(
            model.first_mut(),
            start,
            window,
            first.work,
            first.guess,
        )
        .map_err(|error| map_step(error, CouplingError::First))?;
        advance_window::<T, _, SECOND_SUBSTEPS>(
            model.second_mut(),
            start,
            window,
            second.work,
            second.guess,
        )
        .map_err(|error| map_step(error, CouplingError::Second))?;
        model
            .first()
            .export(first.work, first.output)
            .map_err(CouplingError::First)?;
        model
            .second()
            .export(second.work, second.output)
            .map_err(CouplingError::Second)
    }

    /// Consume the coupling and return its model and reusable workspace.
    #[must_use]
    pub fn into_parts(self) -> (M, PairWorkspace<T>) {
        (self.model, self.workspace)
    }
}

fn checked_transfer<'a, T, FirstError, SecondError, P>(
    policy: &P,
    source: &'a [T],
    scratch: &'a mut [T],
    destination_role: &'static str,
    result_role: &'static str,
) -> Result<Cow<'a, [T]>, CouplingError<T, FirstError, SecondError>>
where
    T: Clone,
    P: Transfer<T>,
{
    let destination_len = scratch.len();
    validate_transfer(destination_role, policy, source.len(), destination_len)?;
    let result = policy
        .transfer(source, scratch)
        .map_err(CouplingError::Transfer)?;
    validate_dimension(result_role, destination_len, result.len())?;
    Ok(result)
}

enum WindowStepError<E> {
    Time(TimeError),
    Subcycle(SubcycleError),
    Partition(E),
}

fn advance_window<T, P, const SUBSTEPS: usize>(
    partition: &mut P,
    start: Instant<T>,
    window: StepSize<T>,
    state: &mut [T],
    input: &[T],
) -> Result<(), WindowStepError<P::Error>>
where
    T: RealField,
    P: Partition<T>,
{
    let plan = SubcyclePlan::<SUBSTEPS>::new().map_err(WindowStepError::Subcycle)?;
    let child = plan.child_step(window).map_err(WindowStepError::Subcycle)?;
    let endpoint = start.advance(window).map_err(WindowStepError::Time)?;
    let mut cursor = start;

    for index in 0..SUBSTEPS {
        let size = if index + 1 == SUBSTEPS {
            endpoint
                .duration_since(cursor)
                .map_err(WindowStepError::Time)?
        } else {
            child
        };
        partition
            .advance(Substep::new(cursor, size, index, SUBSTEPS), state, input)
            .map_err(WindowStepError::Partition)?;
        cursor = cursor.advance(size).map_err(WindowStepError::Time)?;
    }
    Ok(())
}

fn map_step<T, E, FirstError, SecondError>(
    error: WindowStepError<E>,
    wrap: fn(E) -> CouplingError<T, FirstError, SecondError>,
) -> CouplingError<T, FirstError, SecondError> {
    match error {
        WindowStepError::Time(error) => CouplingError::Time(error),
        WindowStepError::Subcycle(error) => CouplingError::Subcycle(error),
        WindowStepError::Partition(error) => wrap(error),
    }
}
