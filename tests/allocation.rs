//! Allocation evidence for reusable coupling workspaces.
//!
//! The measurement window counts allocations made by the calling thread only.
//! A process-wide counter is invalid here: libtest runs the test body on a
//! spawned thread while its main thread keeps inserting the running test into
//! its bookkeeping collections, and parallel tests allocate concurrently, so a
//! process-wide window occasionally absorbs allocations unrelated to
//! the coupling path.

mod support;

use std::alloc::System;

use athena_core::ConvergencePolicy;
use harmonia::{
    FixedRelaxation, FullRelaxation, IdentityTransfer, PairComponents, PairWorkspace, Relaxation,
};
use mnemosyne::counting::{AllocationDelta, CountingAllocator, measure};

use support::{Dimensions, LastObserver, LinearPartition, Scaffold, linear_pair, solve};

#[global_allocator]
static ALLOCATOR: CountingAllocator<System> = CountingAllocator::new(System);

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
    let (workspace, delta) = measure(|| PairWorkspace::<f64>::for_model(&model));
    let _workspace = workspace.expect("asymmetric interfaces match");

    assert_eq!(delta.allocations, 1);
    assert_eq!(delta.reallocations, 0);
    let entries = first.state + second.state + 3 * (first.input + second.input);
    assert_eq!(delta.bytes_allocated, entries * size_of::<f64>());
}

#[test]
fn repeated_window_solves_allocate_nothing_after_workspace_construction() {
    let mut pair = linear_pair::<f64, 2, 3>(
        LinearPartition {
            source: 1.0,
            gain: 0.1,
        },
        LinearPartition {
            source: -0.5,
            gain: -0.2,
        },
    );
    let policy = ConvergencePolicy::new(1.0e-10, 1.0e-10, 32).expect("invariant: valid policy");
    let mut scaffold = Scaffold::new(0.0, 0.0);

    let ((), delta) = measure(|| {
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
    let (result, delta) = measure(|| {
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

    let mut policy = AitkenRelaxation::new(0.05_f64, 1.5, 1e-12).expect("valid bounds");
    let mut first = [0.0; 8];
    let mut second = [0.0; 5];
    let ((), setup) = measure(|| {
        policy
            .update_pair(&mut first, &[1.0; 8], &mut second, &[2.0; 5])
            .expect("first update");
        policy
            .update_pair(&mut first, &[0.5; 8], &mut second, &[1.0; 5])
            .expect("history update");
    });
    assert_eq!(setup.allocations, 1);
    assert_eq!(setup.reallocations, 0);
    assert_eq!(
        setup.bytes_allocated,
        3 * (first.len() + second.len()) * size_of::<f64>()
    );

    let (rejected, reuse) = measure(|| {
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
