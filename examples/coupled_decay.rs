//! Coupled two-rate decay over one heterogeneous-subcycle window.

#![expect(clippy::print_stdout, reason = "example stdout is the deliverable")]

// The book includes this file verbatim as a tested code sample. `mdbook test`
// spawns rustdoc against a staged library path rather than a cargo target, so
// every crate the sample names has to be declared; cargo itself resolves these
// from the extern prelude and ignores the declarations.
extern crate aequitas;
extern crate athena_core;
extern crate harmonia;
extern crate horae;

use core::convert::Infallible;

use aequitas::systems::si::quantities::Time;
use aequitas::systems::si::{dimensions::Dimensionless as Dimension, quantities::Dimensionless};
use athena_core::{AbsoluteTolerance, ConvergencePolicy, NoObserver, RelativeTolerance};
use harmonia::{
    FullRelaxation, IdentityTransfer, PairComponents, PairWorkspace, Partition, PartitionedPair,
    Substep,
};
use horae::time::{Instant, StepSize};

#[derive(Clone, Copy)]
struct Decay {
    rate: f64,
}

impl Partition<f64> for Decay {
    type InputDim = Dimension;
    type OutputDim = Dimension;
    type Error = Infallible;
    type Checkpoint = ();

    fn checkpoint(&self) -> Self::Checkpoint {}

    fn restore(&mut self, _checkpoint: &Self::Checkpoint) {}

    fn state_dimension(&self) -> usize {
        1
    }

    fn input_dimension(&self) -> usize {
        1
    }

    fn output_dimension(&self) -> usize {
        1
    }

    fn advance(
        &mut self,
        substep: Substep<f64>,
        state: &mut [f64],
        input: &[Dimensionless<f64>],
    ) -> Result<(), Self::Error> {
        let step = *substep.size().as_time().as_base();
        state[0] += step * (-self.rate * state[0] + *input[0].as_base());
        Ok(())
    }

    fn export(&self, state: &[f64], output: &mut [Dimensionless<f64>]) -> Result<(), Self::Error> {
        output[0] = Dimensionless::from_base(state[0]);
        Ok(())
    }
}

// Dynamic error erasure is confined to this non-hot example entry boundary.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let model = PairComponents::new(
        Decay { rate: 1.0 },
        Decay { rate: 2.0 },
        IdentityTransfer,
        IdentityTransfer,
        FullRelaxation,
    );
    let workspace = PairWorkspace::for_model(&model)?;
    let mut coupling = PartitionedPair::<_, f64, 2, 4>::new(model, workspace)?;
    let start = Instant::new(Time::from_base(0.0))?;
    let window = StepSize::new(Time::from_base(0.1))?;
    let policy = ConvergencePolicy::new(
        AbsoluteTolerance::from_residual_units(1.0e-12),
        RelativeTolerance::from_ratio(1.0e-12),
        32,
    )?;
    let mut first_state = [1.0];
    let mut second_state = [0.5];
    let mut first_input = [Dimensionless::from_base(0.5)];
    let mut second_input = [Dimensionless::from_base(1.0)];

    let report = coupling.solve_window(
        start,
        window,
        &mut first_state,
        &mut second_state,
        &mut first_input,
        &mut second_input,
        [&policy, &policy],
        &mut NoObserver,
    )?;

    println!(
        "iterations={} first_residual={:.3e} second_residual={:.3e} first={:.6} second={:.6}",
        report.iterations,
        report.first.residual_norm,
        report.second.residual_norm,
        first_state[0],
        second_state[0]
    );
    Ok(())
}
