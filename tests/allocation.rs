//! Allocation evidence for reusable coupling workspaces.
//!
//! The measurement window counts allocations made by the calling thread only.
//! A process-wide counter is invalid here: libtest runs the test body on a
//! spawned thread while its main thread keeps inserting the running test into
//! its bookkeeping collections, and parallel tests allocate concurrently, so a
//! process-wide window occasionally absorbs allocations unrelated to
//! the coupling path.

#[path = "allocation/observe.rs"]
mod observe;
mod support;

use std::{alloc::System, borrow::Cow};

use athena_core::{AbsoluteTolerance, ConvergencePolicy, RelativeTolerance};
use harmonia::{
    CouplingError, FixedRelaxation, FullRelaxation, IdentityTransfer, PairComponents,
    PairWorkspace, PartitionedPair, Relaxation, Transfer, TransferError,
};
use mnemosyne::counting::{AllocationDelta, CountingAllocator};

use support::{Dimensions, LastObserver, LinearPartition, Scaffold, solve};

#[global_allocator]
static ALLOCATOR: CountingAllocator<System> = CountingAllocator::new(System);

#[test]
fn workspace_metadata_uses_two_words_per_region() {
    // Nine buffers: two states, six quantity interface roles, and one
    // base-scalar relaxation scratch. Each buffer owns one fixed region.
    assert_eq!(
        size_of::<
            PairWorkspace<
                f64,
                aequitas::systems::si::dimensions::Dimensionless,
                aequitas::systems::si::dimensions::Dimensionless,
                aequitas::systems::si::dimensions::Dimensionless,
                aequitas::systems::si::dimensions::Dimensionless,
            >,
        >(),
        18 * size_of::<usize>(),
    );
}

#[test]
fn workspace_allocates_only_working_states_and_interfaces() {
    let first = Dimensions {
        state: 3,
        input: 5,
        output: 7,
    };
    let second = Dimensions {
        state: 11,
        input: first.output,
        output: first.input,
    };
    let model = PairComponents::new(
        first,
        second,
        IdentityTransfer,
        IdentityTransfer,
        FullRelaxation,
    );
    let lengths = [
        first.state,
        second.state,
        first.output,
        first.input,
        first.input,
        second.output,
        second.input,
        second.input,
        2 * (first.input + second.input),
    ];
    observe::verify(lengths.map(|n| n * size_of::<f64>()), || {
        PairWorkspace::for_model(&model).expect("asymmetric interfaces match")
    });

    // Both time integrators and the coupling workspace must report to
    // the same hooks while all thirteen allocations are live.
    let mut combined = [0; 13];
    combined[..9].copy_from_slice(&lengths);
    combined[9..].copy_from_slice(&[
        4 * first.state,
        first.state,
        second.state,
        second.state * second.state,
    ]);
    observe::verify(combined.map(|n| n * size_of::<f64>()), || {
        use horae::integration::{ImplicitWorkspace, StepWorkspace};
        (
            PairWorkspace::for_model(&model).expect("coupled states"),
            StepWorkspace::<f64, 4>::new(first.state).expect("explicit stages"),
            ImplicitWorkspace::<f64>::new(second.state).expect("implicit system"),
        )
    });
}

#[derive(Clone, Copy)]
struct ScratchCopy;

impl<D> Transfer<f64, D, D> for ScratchCopy {
    fn destination_dimension(&self, source_dimension: usize) -> usize {
        source_dimension
    }

    fn transfer<'a>(
        &self,
        source: &'a [aequitas::Quantity<f64, D>],
        scratch: &'a mut [aequitas::Quantity<f64, D>],
    ) -> Result<Cow<'a, [aequitas::Quantity<f64, D>]>, TransferError> {
        if scratch.len() != source.len() {
            return Err(TransferError::Dimension {
                expected: source.len(),
                actual: scratch.len(),
            });
        }
        scratch.copy_from_slice(source);
        Ok(Cow::Borrowed(scratch))
    }
}

#[test]
fn repeated_window_solves_allocate_nothing_after_workspace_construction() {
    verify_reuse(IdentityTransfer);
    verify_reuse(ScratchCopy);
}

fn verify_reuse<P>(transfer: P)
where
    P: Transfer<
            f64,
            aequitas::systems::si::dimensions::Dimensionless,
            aequitas::systems::si::dimensions::Dimensionless,
        > + Copy,
{
    let mut pair = PartitionedPair::<_, f64, 2, 3>::for_model(PairComponents::new(
        LinearPartition {
            source: 1.0,
            gain: 0.1,
        },
        LinearPartition {
            source: -0.5,
            gain: -0.2,
        },
        transfer,
        transfer,
        FullRelaxation,
    ))
    .expect("matching linear interfaces");
    let policy = ConvergencePolicy::new(
        AbsoluteTolerance::from_residual_units(1.0e-10),
        RelativeTolerance::from_ratio(1.0e-10),
        32,
    )
    .expect("invariant: valid policy");
    let reject = ConvergencePolicy::new(
        AbsoluteTolerance::from_residual_units(0.0),
        RelativeTolerance::from_ratio(0.0),
        1,
    )
    .expect("valid rejection budget");
    let mut scaffold = Scaffold::new(0.0, 0.0);
    scaffold.first_input[0] = -0.0;
    let snapshot = |s: &Scaffold<f64>| {
        [
            s.first_state[0],
            s.second_state[0],
            s.first_input[0],
            s.second_input[0],
        ]
        .map(f64::to_bits)
    };

    let ((), delta) = observe::quiet(|| {
        let before = snapshot(&scaffold);
        let outcome = solve(
            &mut pair,
            0.25,
            &reject,
            &mut scaffold,
            &mut LastObserver::default(),
        );
        assert!(matches!(
            outcome,
            Err(CouplingError::NotConverged { iterations: 1, .. })
        ));
        assert_eq!(snapshot(&scaffold), before);
        for _ in 0..16 {
            solve(
                &mut pair,
                0.25,
                &policy,
                &mut scaffold,
                &mut LastObserver::default(),
            )
            .expect("contractive pair converges");
        }
    });

    assert_eq!(delta, AllocationDelta::default());
}

#[test]
fn extreme_fixed_relaxation_allocates_nothing() {
    let mut policy = FixedRelaxation::new(0.5_f64).expect("valid unit-interval weight");
    let mut tiny_policy =
        FixedRelaxation::new(f64::from_bits(1)).expect("smallest positive weight is valid");
    let mut first = [f64::MAX; 8];
    let mut second = [-f64::MAX; 8];
    let mut tiny = [-f64::from_bits(1)];
    let (result, delta) = observe::quiet(|| {
        (
            policy.update_pair(&mut first, &[-f64::MAX; 8], &mut second, &[f64::MAX; 8]),
            tiny_policy.update_pair(&mut tiny, &[1.5], &mut [], &[]),
        )
    });
    result.0.expect("the finite midpoints are representable");
    result.1.expect("the subnormal result is representable");
    assert_eq!(first.map(f64::to_bits), [0; 8]);
    assert_eq!(second.map(f64::to_bits), [0; 8]);
    assert_eq!(tiny[0].to_bits(), 1);
    assert_eq!(delta, AllocationDelta::default());
}

#[test]
fn aitken_uses_one_compact_allocation_and_reuses_it_after_rejection() {
    use harmonia::{AitkenRelaxation, RelaxationError};

    let mut policy = {
        let tolerance = aequitas::systems::si::quantities::Dimensionless::from_base(1e-12);
        AitkenRelaxation::new(0.05_f64, 1.5, tolerance, tolerance).expect("valid bounds")
    };
    let mut first = [0.0; 8];
    let mut second = [0.0; 5];
    observe::verify(
        [3 * (first.len() + second.len()) * size_of::<f64>()],
        || {
            let mut measured = policy.clone();
            measured
                .update_pair(&mut first, &[1.0; 8], &mut second, &[2.0; 5])
                .expect("first update");
            measured
                .update_pair(&mut first, &[0.5; 8], &mut second, &[1.0; 5])
                .expect("history update");
            measured
        },
    );
    first.fill(0.0);
    second.fill(0.0);
    policy
        .update_pair(&mut first, &[1.0; 8], &mut second, &[2.0; 5])
        .expect("first update");
    policy
        .update_pair(&mut first, &[0.5; 8], &mut second, &[1.0; 5])
        .expect("history update");
    let (rejected, reuse) = observe::quiet(|| {
        let mut invalid_second = [1.0; 5];
        invalid_second[4] = f64::NAN;
        let before = (first.map(f64::to_bits), second.map(f64::to_bits));
        let rejected = policy.update_pair(&mut first, &[0.5; 8], &mut second, &invalid_second);
        assert_eq!(before, (first.map(f64::to_bits), second.map(f64::to_bits)));

        policy
            .update_pair(&mut first, &[0.5; 8], &mut second, &[1.0; 5])
            .expect("retry after rejection");
        policy.begin_window();
        policy
            .update_pair(&mut first, &[1.0; 8], &mut second, &[2.0; 5])
            .expect("new window");
        rejected
    });
    assert_eq!(rejected, Err(RelaxationError::NonFinite { index: 12 }));
    assert_eq!(reuse, AllocationDelta::default());
}

#[test]
fn rejected_aitken_growth_does_not_allocate_history() {
    use harmonia::{AitkenRelaxation, RelaxationError};

    let mut policy = {
        let tolerance = aequitas::systems::si::quantities::Dimensionless::from_base(1e-12);
        AitkenRelaxation::new(0.05_f64, 1.5, tolerance, tolerance).expect("valid bounds")
    };
    let mut first = [0.0; 16];
    let mut second = [0.0];
    let mut invalid_candidate = vec![2.0; 4_096];
    invalid_candidate[4_095] = f64::NAN;
    let mut expanded = vec![0.0; 4_096];
    policy
        .update_pair(&mut first, &[1.0; 16], &mut second, &[2.0])
        .expect("establish accepted history");

    let (rejected, delta) = observe::quiet(|| {
        policy.update_pair(&mut first, &[0.5; 16], &mut expanded, &invalid_candidate)
    });
    assert_eq!(rejected, Err(RelaxationError::NonFinite { index: 4_111 }));
    assert_eq!(delta, AllocationDelta::default());
    assert_eq!(first.map(f64::to_bits), [1.0_f64.to_bits(); 16]);
    assert!(expanded.iter().all(|value| value.to_bits() == 0));
}

#[test]
fn accepted_shrink_and_regrowth_reuse_the_high_water_mark() {
    use harmonia::AitkenRelaxation;
    let tolerance = aequitas::systems::si::quantities::Dimensionless::from_base(1e-12);
    let mut policy =
        AitkenRelaxation::new(0.05_f64, 1.5, tolerance, tolerance).expect("valid bounds");
    let mut a = [0.0; 7];
    let mut b = [0.0; 5];
    policy
        .update_pair(&mut a, &[1.0; 7], &mut b, &[2.0; 5])
        .expect("initial dimensions");
    let ((), host) = observe::quiet(|| {
        for n in [2, 5, 1, 5] {
            policy
                .update_pair(&mut a, &[3.0; 7], &mut b[..n], &[4.0; 5][..n])
                .expect("fits retained capacity");
            assert_eq!(a.map(f64::to_bits), [3.0_f64.to_bits(); 7]);
            assert!(b[..n].iter().all(|x| x.to_bits() == 4.0_f64.to_bits()));
            a.fill(0.0);
            b.fill(0.0);
        }
    });
    assert_eq!(host, AllocationDelta::default());
}
