//! Differential evidence across const-generic subcycle specializations.

mod support;

use aequitas::systems::si::quantities::Time;
use athena_core::ConvergencePolicy;
use horae::time::Instant;

use support::{
    LastObserver, LinearPartition, Scaffold, linear_pair, solve_linear_pair, solve_slices, window,
};

fn solve<const FIRST: usize, const SECOND: usize>() -> ([f64; 2], [f64; 2]) {
    let mut scaffold = Scaffold::new(0.25, 0.75);
    let policy = ConvergencePolicy::new(0.0, 0.0, 2).expect("invariant: valid iteration policy");

    solve_linear_pair::<f64, FIRST, SECOND>(
        LinearPartition {
            source: 1.0_f64,
            gain: 0.0,
        },
        LinearPartition {
            source: -2.0_f64,
            gain: 0.0,
        },
        0.5,
        &policy,
        &mut scaffold,
    )
    .expect("constant derivative pair converges");

    (
        [scaffold.first_state[0], scaffold.second_state[0]],
        [scaffold.first_input[0], scaffold.second_input[0]],
    )
}

#[test]
fn heterogeneous_subcycle_monomorphizations_share_endpoint_semantics() {
    let coarse = solve::<1, 1>();
    let heterogeneous = solve::<2, 3>();
    let tolerance = 8.0 * f64::EPSILON;

    for (left, right) in coarse
        .0
        .into_iter()
        .chain(coarse.1)
        .zip(heterogeneous.0.into_iter().chain(heterogeneous.1))
    {
        assert!((left - right).abs() <= tolerance);
    }
    assert_eq!(coarse.0[0].to_bits(), 0.75_f64.to_bits());
    assert_eq!(coarse.0[1].to_bits(), (-0.25_f64).to_bits());
    assert_eq!(coarse.1[0].to_bits(), (-0.25_f64).to_bits());
    assert_eq!(coarse.1[1].to_bits(), 0.75_f64.to_bits());
}

#[test]
fn single_steps_reuse_the_rounded_duration_only_within_one_window() {
    let partition = LinearPartition {
        source: 1.0,
        gain: 0.0,
    };
    let mut pair = linear_pair::<f64, 1, 1>(partition, partition);
    let policy = ConvergencePolicy::new(0.0, 0.0, 2).expect("valid policy");

    for (start, span, expected) in [(2.0_f64.powi(52), 1.75, 2.0_f64), (0.25, 0.5, 0.5)] {
        let mut caller = Scaffold::new(0.0, 0.0);
        solve_slices(
            &mut pair,
            Instant::new(Time::from_base(start)).expect("finite start"),
            window(span),
            &mut caller.first_state,
            &mut caller.second_state,
            &mut caller.first_input,
            &mut caller.second_input,
            &policy,
            &mut LastObserver::default(),
        )
        .expect("constant derivative pair converges");
        assert_eq!(caller.first_state[0].to_bits(), expected.to_bits());
        assert_eq!(caller.second_state[0].to_bits(), expected.to_bits());
    }
}
