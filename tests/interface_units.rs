//! Per-interface convergence is independent of the other interface's scale.

use core::convert::Infallible;

use aequitas::systems::si::{
    dimensions::{Length as LengthDim, Pressure as PressureDim},
    quantities::{Length, Pressure},
    units::{Megapascal, Pascal},
};
use athena_core::{AbsoluteTolerance, ConvergencePolicy, RelativeTolerance};
use harmonia::{
    CouplingError, FullRelaxation, IdentityTransfer, PairComponents, Partition, PartitionedPair,
    Substep,
};
use horae::time::{Instant, StepSize};

struct Fluid {
    pressure: f64,
}

impl Partition<f64> for Fluid {
    type InputDim = LengthDim;
    type OutputDim = PressureDim;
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
        _substep: Substep<f64>,
        state: &mut [f64],
        _input: &[Length<f64>],
    ) -> Result<(), Self::Error> {
        state[0] = self.pressure;
        Ok(())
    }

    fn export(&self, state: &[f64], output: &mut [Pressure<f64>]) -> Result<(), Self::Error> {
        output[0] = Pressure::from_base(state[0]);
        Ok(())
    }
}

struct Solid {
    displacement: f64,
}

impl Partition<f64> for Solid {
    type InputDim = PressureDim;
    type OutputDim = LengthDim;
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
        _substep: Substep<f64>,
        state: &mut [f64],
        _input: &[Pressure<f64>],
    ) -> Result<(), Self::Error> {
        state[0] = self.displacement;
        Ok(())
    }

    fn export(&self, state: &[f64], output: &mut [Length<f64>]) -> Result<(), Self::Error> {
        output[0] = Length::from_base(state[0]);
        Ok(())
    }
}

fn reject(pressure: f64) -> CouplingError<f64, Infallible, Infallible> {
    let model = PairComponents::new(
        Fluid { pressure },
        Solid {
            displacement: 1.0e-3,
        },
        IdentityTransfer,
        IdentityTransfer,
        FullRelaxation,
    );
    let mut pair = PartitionedPair::<_, f64, 1, 1>::for_model(model).expect("compatible pair");
    let policy = ConvergencePolicy::new(
        AbsoluteTolerance::from_residual_units(0.0),
        RelativeTolerance::from_ratio(1.0e-6),
        1,
    )
    .expect("valid policy");
    let mut fluid_state = [0.0];
    let mut solid_state = [0.0];
    // The solid already holds the exported pressure. The fluid's displacement
    // guess is 0 m, so the length interface is entirely wrong.
    let mut displacement = [Length::from_base(0.0)];
    let mut traction = [Pressure::from_base(pressure)];
    pair.solve_window(
        Instant::new(aequitas::systems::si::quantities::Time::from_base(0.0)).expect("finite"),
        StepSize::new(aequitas::systems::si::quantities::Time::from_base(1.0)).expect("positive"),
        &mut fluid_state,
        &mut solid_state,
        &mut displacement,
        &mut traction,
        [&policy, &policy],
        &mut athena_core::NoObserver,
    )
    .expect_err("the displacement defect must fail its own criterion")
}

#[test]
fn pressure_scale_does_not_change_the_displacement_decision() {
    let pascal = reject(Pressure::from_unit::<Pascal>(1.0e5_f64).into_base());
    let megapascal = reject(Pressure::from_unit::<Megapascal>(0.1_f64).into_base());
    let raw_megapascal_number = reject(0.1_f64);
    assert_eq!(
        Pressure::from_unit::<Pascal>(1.0e5_f64)
            .into_base()
            .to_bits(),
        Pressure::from_unit::<Megapascal>(0.1_f64)
            .into_base()
            .to_bits()
    );

    let CouplingError::NotConverged {
        first: pascal_length,
        second: pascal_pressure,
        ..
    } = pascal
    else {
        panic!("pascal case must report both interfaces");
    };
    let CouplingError::NotConverged {
        first: megapascal_length,
        second: megapascal_pressure,
        ..
    } = megapascal
    else {
        panic!("megapascal case must report both interfaces");
    };
    let CouplingError::NotConverged {
        first: raw_length,
        second: raw_pressure,
        ..
    } = raw_megapascal_number
    else {
        panic!("a raw 0.1 pressure number must still be judged per interface");
    };

    assert_eq!(
        pascal_length.residual_norm.to_bits(),
        (1.0e-3_f64).to_bits()
    );
    assert!(pascal_length.residual_norm > pascal_length.threshold);
    assert_eq!(pascal_pressure.residual_norm.to_bits(), 0.0_f64.to_bits());
    assert!(pascal_pressure.residual_norm <= pascal_pressure.threshold);
    assert_eq!(
        megapascal_length.residual_norm.to_bits(),
        pascal_length.residual_norm.to_bits()
    );
    assert_eq!(
        megapascal_length.threshold.to_bits(),
        pascal_length.threshold.to_bits()
    );
    assert_eq!(
        megapascal_pressure.residual_norm.to_bits(),
        pascal_pressure.residual_norm.to_bits()
    );
    assert_eq!(
        raw_length.residual_norm.to_bits(),
        pascal_length.residual_norm.to_bits()
    );
    assert_eq!(
        raw_length.threshold.to_bits(),
        pascal_length.threshold.to_bits()
    );
    assert_eq!(raw_pressure.residual_norm.to_bits(), 0.0_f64.to_bits());
    let _ = raw_pressure;
}

#[test]
fn quantity_conversion_preserves_the_pressure_base_value() {
    let pascal = Pressure::from_unit::<Pascal>(1.0e5_f64);
    let megapascal = Pressure::from_unit::<Megapascal>(0.1_f64);
    assert_eq!(
        pascal.into_base().to_bits(),
        megapascal.into_base().to_bits()
    );
    assert_eq!(pascal.into_base().to_bits(), (1.0e5_f64).to_bits());
}
