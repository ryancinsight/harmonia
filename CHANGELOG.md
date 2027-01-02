# Changelog

## 0.4.3 — Unreleased

### Fixed

- [patch] Use Mnemosyne Core with the application allocator on bare metal
  and Mnemosyne Memory on hosted targets, including minimal feature builds.
- [patch] Require Horae 0.10.5 so time and coupling workspaces use one Mnemosyne provider.
- [patch] #159 PairWorkspace owns nine fixed Mnemosyne regions. Aitken retains a single region for unchanged dimensions and validates inputs before replacing history.

All notable changes to Harmonia are documented in this file.

## 0.4.0

- Align the coupling interfaces with Athena Core 0.9, Eunomia 0.14,
  Aequitas 0.14, Gaia Cartesian 0.7 and Horae Time 0.10 for CFDrs.
  Consumers should use the same provider versions for shared types.

## 0.3.0 — Unreleased

### Changed

- [major] Judge each coupling interface with its own Euclidean norm and its
  own Athena policy. `solve_window` takes `[&ConvergencePolicy<T>; 2]` and
  accepts the window only when both interfaces pass. `CouplingReport`,
  `NotConverged`, and `PairObserver` report both residuals and thresholds.
  Rescaling one interface no longer changes the other interface's decision.
- [major] `Partition` input and output slices are Aequitas
  `Quantity<T, D>` values, with associated `InputDim` and `OutputDim`.
  `Transfer<T, DIn, DOut>` carries those dimensions, so an identity transfer
  cannot connect different quantities. `AitkenRelaxation<T, DFirst, DSecond>`
  takes one absolute residual tolerance per interface quantity.
- [major] `GridGeometry::try_new` takes a `GridPlacement` with named
  `spacing` and `origin` fields. The two arrays can no longer be swapped as
  adjacent arguments. `origin` remains an Aequitas `Length` until
  [aequitas#212](https://github.com/ryancinsight/aequitas/issues/212) provides
  an affine position; that row is marked `TODO(aequitas#212)`. Direction
  cosines stay a scalar matrix because aequitas does not yet own that type.
- [major] `FieldEnvelope` requires an explicit dense `RowMajor` or
  `ColumnMajor` marker; compatibility is only available for the same declared
  order. No implicit order, value copy, allocation, or runtime layout field.
- Callers of `harmonia-coupling` 0.2 move with this release. `CFDrs` and
  `ares` declare the package and need these signatures, including
  `GridPlacement { spacing, origin }`, when they adopt 0.3.0.

## 0.2.0 — Unreleased

### Changed

- [patch] Return Horae's `NoProgress` before a partition callback when a
  positive substep rounds back to its starting instant.

- [major] Move to Eunomia 0.13 for scalar traits. `RealField` and
  `NumericElement` bound Harmonia's public relaxation, metric, field and
  pair APIs, so callers must use Eunomia 0.13 too. Harmonia uses only real
  floating-point scalars, so Eunomia's integer division, signed `abs`,
  `Complex` and `UnitScalar` changes do not reach its results.
- [major] Move to Aequitas 0.11, Horae Time 0.7 and Athena Core 0.5. Their
  lengths, times, instants, step sizes and convergence policies appear in
  Harmonia's public API, so callers move these providers together.
- Move the private grid-frame validation to Gaia Cartesian 0.3 and the
  development allocator to Mnemosyne Memory 0.11. The locked graph resolves
  one copy each of Eunomia, Aequitas, Athena Core, Horae Time, Gaia
  Cartesian and Mnemosyne Memory. Harmonia's source and tests are unchanged,
  and the `coupled_decay` example prints the same result.

## 0.1.9

### Changed

- Keep Aitken's accepted residual and factor alongside one staged factor
  in a single allocation. Reuse the storage across coupling windows and
  keep accepted history intact if an update is rejected.
- Evaluate each fixed-relaxation update once on pairs with 4 to 16 entries.
  Temporary stack storage preserves transactional validation without heap
  allocation.
- Share the compensated sum primitive between coupling metrics and
  relaxation. Reuse the already-rounded difference during fixed updates.
- Enforce local lint expectations with a Clippy allowance guard.

## 0.1.8

### Changed

- Reuse each partition's validated child and final step durations across
  fixed-point evaluations within one coupling window. Both partitions use the
  same window endpoint and pass the start into replay.

## 0.1.7

### Changed

- Evaluate defect and candidate norms in shared passes with two independent
  compensated sums. Reuse the exact unit contribution for repeated maxima.
- Retain Aitken history and update staging in shared backing buffers.

## 0.1.6

### Changed

- Store the eight pair workspace buffers in one backing slice. This reduces
  setup allocations and workspace metadata while preserving the existing
  scalar payload, borrowed transfers and allocation-free window reuse.

### Fixed

- Report a typed workspace capacity error when the combined interface and
  state dimensions cannot fit in one slice.

## 0.1.5

### Changed

- Reuse caller state as the window-start snapshot. Pass validated transfer
  results directly to convergence, relaxation, and commit. Each pair allocates
  eight workspace buffers, down from twelve.
- Enable publication of `harmonia-coupling` to crates.io. Use registry
  `athena-core` and the registry development allocator at their existing
  package versions.

## 0.1.4 — 2026-11-06

### Fixed

- Return the candidate exactly for unit fixed-relaxation weight. When the
  difference of finite endpoints overflows, evaluate the convex update instead
  of rejecting a finite result. Retain the native-precision subtraction
  residual when a finite difference rounds, reducing cancellation error. Near
  underflow, retain product tails to resolve subnormal halfway cases.

### Changed

- Refresh the development-only transitive `themis-topology` lock to the
  current compatible default-branch revision, 0.11.5.

## 0.1.3 — 2026-11-05

### Fixed

- Validate a reused workspace against the current pair model before starting
  a window. Incompatible dimensions now return a typed error instead of
  handing incorrectly sized buffers to a partition. Both transfer directions
  also validate successful result lengths before copying them. Errors leave
  caller slices unchanged; compatible workspaces and transfers remain reusable.

## 0.1.2 — 2026-11-05

### Fixed

- Compute Aitken secant factors with native binary scaling and compensated
  multiplication/division. Finite residuals no longer produce a false minimum
  factor when their difference overflows, or a spurious nonfinite error when
  their product with the previous factor overflows. Subnormal intermediates
  retain their range. Absolute tolerance, configured bounds, window history,
  and transactional errors for genuinely nonfinite factors remain unchanged.

## 0.1.1 — 2026-10-30

### Fixed

- Accumulate coupling defect and candidate norms with native-precision scaling
  and compensated rounding residuals through finalization.
  Nonzero tiny/subnormal defects no longer become false zero-residual success,
  and large finite norms no longer fail because their component squares
  overflow. Nonfinite values and genuinely unrepresentable norms still return
  `NonFiniteMetric` without changing caller slices. Public APIs, policy,
  dependency requirements, and first-party source revisions are unchanged.

## Unreleased

### Changed

- **Breaking:** Set the Cargo package name to `harmonia-coupling` while keeping the
  Rust library name `harmonia` and Git-only distribution. Consumers declare
  `harmonia = { package = "harmonia-coupling", git = "https://github.com/ryancinsight/harmonia" }`
  and keep their `harmonia::` imports.

- Follow the current provider cohort. `aequitas` moves to 0.3.1, `eunomia` to
  0.10.0, `athena-core` to 0.3.2, `horae-time` to 0.2.2, and the dev-only
  `mnemosyne-memory` to 0.10.1; the lock resolves each at its published
  revision. One git source resolves to one revision, so every edge that names
  a provider repository has to agree on a version or the resolver refuses the
  pair. `athena-core` and `eunomia` are the two that gated the set: Athena
  0.3.0 still required Eunomia 0.9, which no longer resolves against the
  current Eunomia source.
- Make relaxation a mutable pair-level contract so stateful policies can use the
  complete coupled defect and retain history across iterations without a
  consumer-owned loop or adapter.
- The identity transfer validates that caller-provided scratch storage has
  exactly the destination dimension, returning a typed `TransferError::Dimension`
  on mismatch instead of silently ignoring the scratch. The transfer contract
  documents the invariant so every boundary validates consistently. A
  value-semantic test pins the rejection.
- Align the direct Eunomia scalar dependency with the canonical `0.7.0` Git
  source (URL-only form, chases main HEAD `c65e324` carrying NEON F8
  vectorization past the v0.7.0 tag), matching athena/horae/aequitas and
  collapsing the dual-source-ID collision that broke `T: RealField`
  resolution across the ConvergencePolicy surface.

### Added

- Transactional Jacobi partitioned coupling over two independently subcycled
  partitions.
- Borrow-preserving transfer contracts, const-generic index transfer, and
  zero-sized identity and full-relaxation policies.
- Reusable coupling workspaces with allocation-free window solves.
- Analytical, property, differential, layout, and allocation evidence for the
  Phase 0 coupling laws.
