//! Differential evidence across const-generic subcycle specializations.

mod support;

use aequitas::systems::si::quantities::Time;
use athena_core::{AbsoluteTolerance, ConvergencePolicy, RelativeTolerance};
use horae::time::Instant;

use support::{
    LastObserver, LinearPartition, Scaffold, linear_pair, solve_linear_pair, solve_slices, window,
};

fn solve<const FIRST: usize, const SECOND: usize>() -> ([f64; 2], [f64; 2]) {
    let mut scaffold = Scaffold::new(0.25, 0.75);
    let policy = ConvergencePolicy::new(
        AbsoluteTolerance::from_residual_units(0.0),
        RelativeTolerance::from_ratio(0.0),
        2,
    )
    .expect("invariant: valid iteration policy");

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
    let policy = ConvergencePolicy::new(
        AbsoluteTolerance::from_residual_units(0.0),
        RelativeTolerance::from_ratio(0.0),
        2,
    )
    .expect("valid policy");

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

#[expect(
    clippy::type_complexity,
    reason = "the test checks the public typed failure"
)]
fn solve_large_f32<const FIRST: usize>(
    start: f32,
    span: f32,
) -> (
    Result<(), harmonia::CouplingError<f32, core::convert::Infallible, core::convert::Infallible>>,
    [f32; 4],
) {
    use aequitas::systems::si::quantities::Dimensionless;

    let partition = LinearPartition {
        source: 1.0,
        gain: 0.0,
    };
    let mut pair = linear_pair::<f32, FIRST, 1>(partition, partition);
    let policy = ConvergencePolicy::new(
        AbsoluteTolerance::from_residual_units(0.0),
        RelativeTolerance::from_ratio(0.0),
        3,
    )
    .expect("valid policy");
    let mut first = [0.0];
    let mut second = [0.0];
    let mut first_input = [Dimensionless::from_base(0.0)];
    let mut second_input = [Dimensionless::from_base(0.0)];
    let result = pair.solve_window(
        Instant::new(Time::from_base(start)).expect("finite start"),
        window(span),
        &mut first,
        &mut second,
        &mut first_input,
        &mut second_input,
        [&policy; 2],
        &mut LastObserver::default(),
    );
    (
        result.map(|_| ()),
        [
            first[0],
            second[0],
            *first_input[0].as_base(),
            *second_input[0].as_base(),
        ],
    )
}

#[test]
fn large_f32_start_uses_one_span_for_coarse_and_fine_partitions() {
    // At 1000, a binary32 tick is 2^-14. The rounded endpoint is 16
    // ticks away, enough for 10 positive substeps.
    let expected = 0.000_976_562_5_f32.to_bits();
    for (result, values) in [
        solve_large_f32::<1>(1000.0, 0.001),
        solve_large_f32::<3>(1000.0, 0.001),
        solve_large_f32::<10>(1000.0, 0.001),
    ] {
        result.expect("each subcycle can advance the clock");
        assert_eq!(values.map(f32::to_bits), [expected; 4]);
    }
}

#[test]
fn signed_f32_window_allows_rounding_when_a_partition_integrates_durations() {
    // This window crosses zero. The constant-derivative partition sums
    // rounded durations; that is not the schedule's stored endpoint.
    let start = f32::from_bits(0xc490_a94b);
    let requested = f32::from_bits(0x4688_abf7);
    let endpoint = f32::from_bits(0x467f_42c5);
    assert_eq!((start + requested).to_bits(), endpoint.to_bits());
    let (result, values) = solve_large_f32::<2>(start, requested);
    result.expect("both steps advance through the signed window");
    let [fine, coarse, first_exchange, second_exchange] = values;
    assert_eq!(coarse.to_bits(), 0x4688_abf7);
    assert_eq!(fine.to_bits(), 0x4688_abf8);
    assert_eq!(first_exchange.to_bits(), coarse.to_bits());
    assert_eq!(second_exchange.to_bits(), fine.to_bits());
    // Independently determined midpoint and final duration. Even adding
    // just that single rounded duration to its midpoint can differ by 1 ULP.
    let midpoint = f32::from_bits(0x45ed_2d9b);
    let last_size = f32::from_bits(0x4608_abf8);
    assert_eq!((midpoint + last_size).to_bits(), 0x467f_42c6);
}

#[test]
fn unresolved_f32_subcycle_rejects_without_committing_caller_buffers() {
    // The rounded endpoint is three ticks away. Ten strictly increasing
    // substeps are not representable, even though the one-step plan works.
    let (result, values) = solve_large_f32::<10>(1000.0, 0.0002);
    assert_eq!(
        result,
        Err(harmonia::CouplingError::Time(
            horae::time::TimeError::NoProgress
        ))
    );
    assert_eq!(values.map(f32::to_bits), [0; 4]);
}
