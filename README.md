# Harmonia

`PairWorkspace` owns nine fixed Mnemosyne regions. Aitken retains a single region for unchanged dimensions and validates inputs before replacing history.

For bare-metal targets (`target_os = "none"`), disable default features.
Mnemosyne Core uses the global allocator supplied by the application.
Hosted targets use Mnemosyne Memory even with default features disabled.
The library never installs a global allocator.

Harmonia is the Atlas owner for multiphysics coupling mechanics. Phase 0
provides transactional, synchronous Jacobi partitioned iteration across one
time window. It composes:

- Horae for typed simulation time and const-generic subcycle ratios;
- Athena Core for convergence policy and iteration observation;
- Eunomia for native-precision real scalar contracts.

Physics models remain in their domain packages. Harmonia receives borrowed
partition state and interface slices; it owns no mesh, field, material law,
linear solver, accelerator, or runtime.

## Package and Rust library names

The Cargo package is `harmonia-coupling`. The Rust library is still
`harmonia`, so callers keep their existing `harmonia::` imports. The package
name in a registry dependency is `harmonia-coupling`. Select the same
`athena-core` source for direct dependencies that supply convergence policy
or observer types to Harmonia.

## Typed physical-field boundary

`GridGeometry<T, RANK>` validates cell extents, positive finite SI spacing,
finite origin coordinates, and direction-cosine orthonormality. A
`FieldEnvelope<'a, T, D, RANK, L>` then borrows exactly one Aequitas
`Quantity<T, D>` per cell and associates the values with a Horae simulation
instant. The envelope has no allocation or value copy, while `D` prevents a
consumer that accepts an intensity field from receiving a volumetric power
density field. The required `RowMajor` or `ColumnMajor` constructor marker
fixes which slot holds each cell. For shape `[n0, n1]`, row-major (C order)
uses slot `i * n1 + j` and column-major (Fortran order) uses `j * n0 + i`.
The convention extends across all axes; there is no implicit default. The
caller must supply matching contiguous storage and explicitly convert other
layouts before wrapping.

Geometry compatibility is exact: shape, spacing, origin, direction cosines,
and simulation time must match, and the declared order must agree at compile
time before two envelopes are exchanged. Harmonia
owns this orchestration contract; Aequitas remains the single source of truth
for quantity dimensions. Mesh interpolation, unit conversion, and solver
source-term adapters remain in the consuming domain packages and are not
implied by this boundary.

## Phase 0 contract

`PartitionedPair<M, T, FIRST_SUBSTEPS, SECOND_SUBSTEPS>` advances two
partitions from the same window-start snapshot, including partition-owned
replay checkpoints. Each fixed-point iteration restores and advances both
partitions independently, transfers their exported interface values, checks
each interface's raw fixed-point defect against its own Athena policy, and
applies relaxation only when another iteration is required. The two defects
are not added into one norm: a pressure interface and a displacement
interface each keep the scale of their own quantity. Each Euclidean norm uses
scaled accumulation in the selected scalar precision, preserving representable
tiny and large norms without squaring their unscaled components.

Aitken's componentwise secant uses native binary scaling to preserve finite
factors across overflowing or subnormal intermediates. Each interface has its
own absolute denominator tolerance; genuinely nonfinite factors remain typed
errors.

The four caller slices — two states and two interface guesses — change only on
convergence. Every error, including iteration-budget exhaustion, leaves those
slices unchanged. The model is outside that transaction: partitions may retain
the state of the last attempted evaluation. Stateful relaxation history is
scoped to one window, so a new solve starts Aitken from its clamped unit factor
while reusing previously allocated capacity. Workspace allocation occurs during
construction. Nine Mnemosyne regions hold two states, six interface buffers
and relaxation scratch. Repeated solves with borrowed transfer policies
reuse disjoint slices without allocation.

A solve reads the model's declared dimensions and validates its workspace
before resetting relaxation or calling partition checkpoint, restore, advance,
or export methods. Incompatible workspace or transfer-result dimensions
produce a typed error and preserve the caller slices.

```rust
use aequitas::systems::si::{
    dimensions::Dimensionless as Dimension, quantities::Dimensionless,
};
use aequitas::systems::si::quantities::Time;
use athena_core::{AbsoluteTolerance, ConvergencePolicy, NoObserver, RelativeTolerance};
use harmonia::{
    FullRelaxation, IdentityTransfer, PairComponents, PairWorkspace, Partition,
    PartitionedPair, Substep,
};
use horae::time::{Instant, StepSize};

#[derive(Clone, Copy)]
struct Driven {
    gain: f64,
}

impl Partition<f64> for Driven {
    type InputDim = Dimension;
    type OutputDim = Dimension;
    type Error = core::convert::Infallible;
    type Checkpoint = ();

    fn checkpoint(&self) -> Self::Checkpoint {}
    fn restore(&mut self, _checkpoint: &Self::Checkpoint) {}

    fn state_dimension(&self) -> usize { 1 }
    fn input_dimension(&self) -> usize { 1 }
    fn output_dimension(&self) -> usize { 1 }

    fn advance(
        &mut self,
        step: Substep<f64>,
        state: &mut [f64],
        input: &[Dimensionless<f64>],
    ) -> Result<(), Self::Error> {
        state[0] += *step.size().as_time().as_base() * (1.0 + self.gain * *input[0].as_base());
        Ok(())
    }

    fn export(&self, state: &[f64], output: &mut [Dimensionless<f64>]) -> Result<(), Self::Error> {
        output[0] = Dimensionless::from_base(state[0]);
        Ok(())
    }
}

let model = PairComponents::new(
    Driven { gain: 0.2 },
    Driven { gain: 0.1 },
    IdentityTransfer,
    IdentityTransfer,
    FullRelaxation,
);
let workspace = PairWorkspace::for_model(&model).unwrap();
let mut coupling = PartitionedPair::<_, f64, 2, 3>::new(model, workspace).unwrap();
let mut first = [0.0];
let mut second = [0.0];
let mut first_input = [Dimensionless::from_base(0.0)];
let mut second_input = [Dimensionless::from_base(0.0)];
let start = Instant::new(Time::from_base(0.0)).unwrap();
let window = StepSize::new(Time::from_base(0.25)).unwrap();
let policy = ConvergencePolicy::new(AbsoluteTolerance::from_residual_units(1.0e-12), RelativeTolerance::from_ratio(1.0e-12), 16).unwrap();

let report = coupling
    .solve_window(
        start,
        window,
        &mut first,
        &mut second,
        &mut first_input,
        &mut second_input,
        [&policy, &policy],
        &mut NoObserver,
    )
    .unwrap();

assert!(report.first.residual_norm <= report.first.threshold);
assert!(report.second.residual_norm <= report.second.threshold);
```

## Mathematical evidence

For a contraction `F` with factor `q < 1`, a computed interface iterate `x`
and fixed point `x*` satisfy

`||x - x*|| <= ||F(x) - x|| / (1 - q)`.

The proof and its assumptions are recorded in
[ADR 0001](docs/adr/0001-partitioned-coupling-boundary.md). The test suite
checks this bound against an independently solved linear coupled system,
instantiates the generic algorithm at `f32` and `f64`, compares heterogeneous
subcycle specializations, proves transactional failure behavior, and measures
zero allocations after workspace construction.

## Scope boundary

Phase 0 intentionally excludes waveform interpolation, more than two
partitions, Gauss-Seidel ordering, Anderson-style quasi-Newton acceleration,
distributed scheduling, and conservation-aware nonmatching-mesh transfer. Those
capabilities require additional present contracts; they are not hidden behind
stubs or feature flags. The typed physical-field boundary is a metadata and
borrowed-value contract only; it does not implement those operations.
