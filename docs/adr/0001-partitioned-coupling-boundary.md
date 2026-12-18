# ADR 0001: Partitioned coupling boundary

- Status: Accepted
- Change class: minor, architectural
- Date: 2026-07-20
- Revision: 2026-09-24 — ADR 0004 adds partition-owned replay checkpoints so
  every iteration evaluates the same fixed map.
- Revision: 2026-09-28 — scope transactions and reset per-window relaxation.
- Revision: 2026-11-05 — validate reused workspaces and transfer results.
- Revision: 2026-12-17 — judge each interface norm separately.

## Context

Atlas domain packages repeatedly need to exchange interface state, advance
heterogeneous physics solvers on independent time grids, relax interface
updates, and terminate a fixed-point iteration. The partitioned approach
decomposes a coupled system into separately advanced partitions
([Felippa, Park, and Farhat, 2001, section 1](https://doi.org/10.1016/S0045-7825(00)00391-1)).
Waveform relaxation admits independent time discretizations; Jacobi waveform
iteration advances subproblems independently before exchanging interface
functions
([Meisrimel and Birken, 2021, sections 1 and 3](https://arxiv.org/abs/2106.13147)).

Horae already owns simulation time and const-generic subcycle ratios. Athena
Core already owns validated convergence thresholds and allocation-free
iteration observation. Duplicating either law in Harmonia would create a
second source of truth.

## Decision

Phase 0 is one `no_std + alloc` crate. It owns a two-partition synchronous
Jacobi fixed-point iteration over one time window:

1. Snapshot caller-owned states, interface guesses, and each partition's
   internally owned replay state.
2. Begin a fresh relaxation window without discarding reusable capacity.
3. Restore both partition checkpoints and caller-state work buffers from the
   window-start snapshots.
4. Advance each partition over the window using its const-generic Horae
   subcycle plan.
5. Export and transfer both interface states.
6. Check each interface's unrelaxed Euclidean defect in that interface's
   own quantity. The pair commits only when every interface satisfies its
   own Athena policy. The product-space norm `hypot(r_1, r_2)` remains a
   valid a-posteriori residual for the contraction theorem; it is not the
   stopping rule.
7. Commit work states and `F(x)` only when both policies accept.
8. Otherwise compute `x <- x + omega (F(x) - x)` and repeat.

Transfer implementations return `Cow<'a, [T]>`. Identity transfer returns the
source borrow; index transfer writes caller-owned scratch and returns that
borrow. Neither path allocates. Static transfer and relaxation policies are
zero-sized types. The complete loop is generic over the pair model, scalar,
transfer, relaxation, observer, and two const subcycle ratios; Rust
monomorphizes the operation without vtables.

The workspace owns fixed `Box<[T]>` buffers. `PairWorkspace::for_model`
validates the model dimensions and transfers when allocating. Since a workspace
can be supplied to another model, each solve reads its declared dimensions and
checks the current transfer destinations before resetting relaxation or
calling partition checkpoint, restore, advance, or export methods. Each
transfer's destination is checked again immediately before invocation, and
each successful result before its copy. A mismatch returns a typed dimension
error while retaining the caller transaction. A solve with a static
relaxation policy performs no allocation; stateful policies own retained history
explicitly.

## Theorems and proof obligations

### Transaction theorem

**Claim.** On error, the first and second state and input slices equal their
entry values.

**Proof.** The algorithm copies caller slices into workspace snapshots and
mutates only workspace buffers during every iteration. The only writes to
caller slices occur together in the convergence branch immediately before the
success report. Every error path returns before that branch. Therefore an
error performs no caller-visible write. The regression test compares every
slice bit-for-bit after forced nonconvergence.

The claim excludes the pair model. A partition is restored before each
evaluation, then may retain the last attempted model state after success or
error. A new `solve_window` invokes `begin_window` after slice validation, so
abandoned Aitken history cannot seed the next window. Model rollback remains
outside this decision, as recorded in ADR 0004.

### Contraction residual theorem

Let `F: W -> W` be a contraction on a closed subset of a Banach space with
factor `0 <= q < 1`, and let `x* = F(x*)`. For any `x in W`, define
`r = ||F(x) - x||`. Then:

`||x - x*|| <= r / (1 - q)`.

**Proof.** By the triangle inequality and contraction property,

`||x - x*|| <= ||x - F(x)|| + ||F(x) - F(x*)||`

`<= r + q ||x - x*||`.

Moving the final term to the left yields
`(1 - q) ||x - x*|| <= r`, and division by positive `1 - q` proves the
claim. This is the standard a-posteriori contraction estimate; compare
[Banach fixed-point theorem, Theorem 1.27](https://www.numa.uni-linz.ac.at/Teaching/LVA/2010w/NuPDE/banach.pdf).
The analytical linear-pair test independently solves the fixed point and
asserts this bound with a rounding allowance derived from machine epsilon.

### Relaxation-honesty theorem

**Claim.** A relaxation weight cannot cause false convergence.

**Proof.** The convergence predicate consumes `||F(x) - x||` before relaxation.
The scaled update `omega (F(x) - x)` is never passed to Athena. Therefore
choosing `omega` near zero cannot reduce the checked defect. A regression test
uses a tiny positive weight, a nonzero constant defect, and a tolerance between
the scaled update and raw defect; the solve must exhaust its budget.

### Subcycle endpoint invariant

Each partition targets its const-generic number of positive substeps.
Horae validates the count and requested child duration. Harmonia computes a
shared representable endpoint once and derives each interior boundary from
the original start and the effective span, not by advancing the previous
rounded boundary. Each substep's start is the preceding boundary and its
duration is the typed difference to the next one. The final stored boundary
is the shared endpoint. A grid that cannot advance reports a typed error.

Reconstructing a boundary by adding a rounded duration to a start, or summing
all durations inside a partition, can incur ordinary scalar rounding. The
contract is a shared boundary grid without cumulative clock drift, not
bit-exact independent integration. Differential tests cover
subdivision-invariant systems and signed windows that cross zero.

### Metric range invariant

The metric first finds the largest finite magnitude `scale`, then reduces
`(x_i / scale)²`. A maximum contributes exactly one, so a nonzero maximum
survives when its unscaled square would underflow. Ratios are at most one;
for supported native `f32`/`f64`, the addressable component count cannot
overflow the scaled sum. Zero vectors return zero after all inputs are
validated. Neither pass allocates.

Scaling alone is insufficient at the upper boundary: rounded division,
summation, square root and multiplication can turn a finite norm into infinity.
The reduction therefore retains the division residual
`fma(-ratio, scale, |x|) / scale` and the product residual
`fma(ratio, ratio, -square)`. TwoSum carries low-order addition residuals in
a second value of the same scalar type. The square-root correction is
`(fma(-root, root, sum.high) + sum.low) / (2 * root)`. Product FMA then carries
that correction into the final result. For scales above one, multiplying the
scale by one half creates room to apply the correction before restoring the
factor of two. At scales at most one this halving is omitted, preserving
minimum subnormal inputs. This is compensated native arithmetic, with no
wider scalar, clamping, adjusted convergence tolerance or extra allocation.
It does not claim exact real arithmetic or universal correct rounding.

Both defect and candidate use the same private implementation. Nonfinite
components, overflowing subtractions and unrepresentable final norms remain
`NonFiniteMetric`. Athena policy and the caller transaction are unchanged.
Tests cover all binary scales with representable `3-4-5` norms, a
multidimensional `3-4-12-13` oracle, nonfinite transactions, and exact-integer
certificates on both sides of the f32/f64 maximum range boundary. In the f64
witness, `MAX² - (x²+y²) = 53289514649133936 * 2^1938 > 0`; the adjacent upper
input exceeds the IEEE overflow midpoint and must still be rejected.

## Rejected alternatives

- Consumer-owned coupling loops: rejected because they duplicate convergence,
  transfer, transaction, and subcycle mechanics across domain packages.
- Dynamic trait objects: rejected because the implementation set is known at
  each call site and static dispatch preserves inlining and scalar/backend
  specialization.
- Harmonia-owned time or convergence types: rejected because Horae and Athena
  are the authoritative providers.
- An extensible N-partition graph in Phase 0: rejected because no stable
  scheduling and ownership contract exists yet; speculative graph machinery
  would add indirection without a present requirement.

## Verification

- Analytical fixed-point and contraction-bound oracle.
- Property tests over contractive linear maps.
- Differential tests across `f32`/`f64` and heterogeneous subcycle ratios.
- Transaction, non-finite, dimension, transfer, and relaxation boundary tests.
- Pointer identity and `Cow::Borrowed` assertions for identity transfer.
- Type-layout assertions for zero-sized static policies.
- Allocation instrumentation proving repeated solves allocate zero times after
  workspace construction.
- Release assembly from
  `cargo rustc --test codegen_equivalence --release -- --emit=asm` contains one
  `generic_full_update` body and routes both generic and handwritten-reference
  calls to it; LLVM merged the identical implementations.
- Format, no-default-features check, Clippy with warnings denied, nextest,
  doctests, docs, example, and cargo-deny; the SemVer baseline limitation is
  recorded below.

`cargo-semver-checks` cannot establish a Phase 0 baseline: crates.io already
contains an unrelated music-theory package named `harmonia` at `0.1.0`.
Harmonia is `publish = false`; the registry package is not an API predecessor.
SemVer comparison begins from this repository's first published Git contract.
