# Harmonia correctness audits

## #159 [patch] Workspace ownership

The registry already contains 0.4.2. Target 0.4.3 with staged Mnemosyne
`85c7f70c` and recheck archive checksums after publication.

At `f037b11`, disabling default features still selected hosted Memory
0.18.0-alpha.5. The `aarch64-unknown-none` build failed with E0463 in Melinoe.
[Mnemosyne ADR 0016](https://github.com/ryancinsight/Mnemosyne/issues/474)
binds fixed regions to the application allocator on `target_os = "none"`.
The no-default ARM graph contains Core 0.10.0-alpha.1 without hosted Memory.
A separate consumer linked the staged packages with `linked_list_allocator`
for ARM. This checks linkage only. Hardware execution remains unverified.

Hosted builds use Memory 0.18.0-alpha.6 with or without default features.
With Horae 0.10.2 the joint test observed only nine coupling buffers.
Staged Horae 0.10.5 adds four time integration buffers. All thirteen live
allocations have distinct addresses and the expected sizes, with matching
releases and zero host traffic. Aitken reuses capacity through shrink and
regrowth and preserves accepted history on rejection.
Repeat the staged checks against published packages before release.

<a id="atlas-harmonia-allowattr-008"></a>
## Test fixture lint handling

`ATLAS-HARMONIA-ALLOWATTR-008` is resolved in the 0.1.9 candidate.
The shared test fixtures compile without a blanket dead-code allowance.
Clippy now denies allowance attributes to keep suppressions scoped with
expectations.

## Verified downstream provider migration

A new external Cargo project resolved the consuming package without a pre-existing lock or provider overrides. Its registry graph includes `horae-time 0.4.0`. The committed lock passes 91 executed tests covering checkpoint replay, failed advances and the partitioned interface solve (0 tests excluded or skipped in that run).

## Historical Git release baseline

Reviewed Harmonia 0.1.4 at [3f3b0fd49273](https://github.com/ryancinsight/harmonia/tree/3f3b0fd49273ac4ab5c2a4ad679dd7f2818e8659). That revision disabled Cargo publication. See the [current registry baseline](backlog.md#release-baseline).

The [sprint checklist](docs/release-checklist.md) records the current contract and numerical acceptance criteria.

## ATLAS-HARMONIA-FIXED-RANGE-011 — Fixed relaxation range — 2026-11-06 [patch]

At `5db5f4afdbb758516ae9e70a84f4e13526896ee6`, unit weight applied to a
finite maximum and candidate one returned zero, while half weight applied to
opposite finite extrema returned a nonfinite error for a representable zero
midpoint. Both failures were reproduced through the public API in f32 and f64.
For a near-unit weight, an inexact but finite difference also turned an
exact result of `-2^(-2p)` into `-2^(-p)` at precision `p`.

The unit-weight path returns the candidate while retaining transactional input
validation. An exact finite difference keeps the existing fused update; an
inexact one retains its subtraction residual with a second fused operation.
An overflowed finite difference uses native-precision compensated arithmetic.
Regressions cover both scalar precisions, wrapper scalars, cancellation,
signed zero, ordinary fused results, and transactional rejection. Near
underflow, exponent-tagged native-scalar terms preserve product tails through
exact midpoint comparisons, including ties-to-even and signed-zero results.
Publication remains disabled; delivery and final qualification are recorded
in the repair.

## ATLAS-HARMONIA-WORKSPACE-010 — Workspace/model agreement — 2026-11-05 [patch]

At `f20b831e5508f3b6c82978cf99e18abb0261b39a`, a workspace valid for a
one-output model could be supplied to a different valid two-output model.
Correct caller slices then led the partition export to receive a one-entry
buffer and panic. A matching workspace solves the same linear system. Another
foreign-workspace case returned a later transfer error after first clearing
previously retained Aitken history.

Each solve reads all six model dimensions and checks both transfer destinations
before relaxation reset or partition checkpoint, restore, advance, or export.
Each destination is rechecked immediately before invocation, and returned
transfer lengths before copying. Tests cover both directions, model replacement
and recovery, retained Aitken history, caller transaction on errors, and
analytical matching-workspace controls. The existing broader error-path and
conservation items remain open. Delivery evidence belongs to the repair pull
request; publication remains disabled.

## ATLAS-HARMONIA-AITKEN-RANGE-009 — Aitken secant range — 2026-11-05 [patch]

At `f0ceba6ed8205981f314382da08f059d4bc0743a`, two public-API
regressions fail: opposite finite residuals overflow their difference and
manufacture the minimum factor; a finite FMA update then suffers a spurious
nonfinite secant error from its unscaled product. Open PRs #75/#76 and #88
do not change this path and remain untouched.

Binary exponent separation and native FMA rounding corrections repair both
witnesses. Analytical coverage spans f32/f64 binary scales, subnormal factor
cancellation, the largest finite factor, absolute-tolerance equality, and
transactional rejection of genuine factor overflow. No bound, tolerance,
dependency requirement, external lock record, or publication setting changes.

Source repair and independent source review are complete. The 54 native
tests, MSRV, Clippy, SemVer, supply-chain, and pinned book checks pass.
Final hosted delivery and documentation deployment are tracked by
[Harmonia #91](https://github.com/ryancinsight/harmonia/pull/91). The active
backlog retains only outstanding work; this completed repair is archived here.

## Metric audit — 2026-10-30

The metric-range repair [patch] investigates the current public coupling
solver at `517721292732779767ba17e77ef85ae62f198ad0`. Open PRs #75/#76
preserve old lock/manifest rescue work, and #88 owns hook rollout; none changes
the metric path. Those branches are preserved.

The unscaled sum of squares erases tiny nonzero residuals and overflows on
finite large norms. The unchanged source fails three new public-API tests:
tiny and subnormal residuals return success with zero residual, while a
large representable norm returns `NonFiniteMetric`. The fix applies one
native-precision scaled norm algorithm to both metric reductions. Acceptance
uses analytical Pythagorean witnesses, not changed convergence tolerances.

Independent review also reproduces an upper-boundary failure of scaling alone:
a norm below f64::MAX still rounds to infinity. Native compensation through
division, squared terms, reduction, square root and product resolves that
witness; exact-integer f32/f64 certificates distinguish the adjacent genuine
overflow case. Final local, independent review and hosted delivery receipts
belong to the pull request.
This audit does not close broader error-path or transfer coverage items.

## Delivered CI and documentation work

### ADR index names a generator that does not exist

Delivered item `ATLAS-HARMONIA-ADRGEN-006`.

- Outcome: the ADR index claim matches the repository, and the check runs in
  CI.
- Evidence of the gap: `docs/adr/README.md:3` says the file is generated by
  `scripts/adr-index.py` and must not be hand-edited, with `generate` and
  `check` subcommands. There is no `scripts/` directory in the repository and
  no CI step invokes either subcommand (`.github/workflows/ci.yml`).
- Scope: either commit the generator and wire `check` into CI, or delete the
  generated-by comment and maintain the index by hand as a same-change doc-sync
  obligation. Prefer the generator: three ADRs already drift-prone by hand.
- Non-goals: ADR content changes.
- Acceptance oracle: `check` fails on a hand-added ADR that is missing from the
  index, and passes at HEAD; the CI job runs it.
- Dependencies: none.
- Risk/change class: `[pm-hygiene]`/`[docs]`, `[patch]`. Effort S.
- **Closed 2026-09-02 on the merged tree.** Delivered by PR #12 and #14: the
  generator is atlas's, called through the shared reusable workflow rather
  than copied here (`.github/workflows/adr-index.yml` → `adr-index-guard.yml`
  with `strict: true`), and `docs/adr/README.md` names it. The item's
  preferred branch — commit a generator — was the wrong one: atlas owns the
  single generator for the fleet, so adopting it is what keeps the index from
  drifting per repo.

### CI gate floor incomplete

Delivered item `ATLAS-HARMONIA-GATES-007`.

- Outcome: gates run against the committed lockfile, verify the declared MSRV,
  and cover public-surface compatibility.
- Evidence of the gap: no cargo invocation in `.github/workflows/ci.yml:26-38`
  passes `--locked`, so CI does not test the committed `Cargo.lock`;
  `Cargo.toml:5` declares `rust-version = "1.95"` while
  `rust-toolchain.toml:2` pins `1.97.0` and no job builds at the 1.95 floor, so
  the MSRV claim is unverified; there is no dependency cache restore, and no
  `cargo-semver-checks` step despite a fully public API surface.
- Scope: `.github/workflows/ci.yml` only.
- Non-goals: adding feature flags, or a mutation/coverage suite (separate
  item if wanted).
- Acceptance oracle: every cargo step carries `--locked`; an `msrv` job builds
  the crate on 1.95 and fails if the floor is wrong; `cargo-semver-checks`
  runs on pull requests touching `src/`; job wall clock stays within the
  five-minute verification target with the cache restored.
- Dependencies: none.
- Risk/change class: `[verification]`, `[patch]`. Effort S.
- **Delivered 2026-09-02.** Every resolving cargo step in `verify` carries
  `--locked` (`cargo fmt` does not resolve, so it does not take the flag); a
  `msrv` job builds `--locked --all-features --all-targets` at the declared
  1.95 floor; the shared atlas SemVer gate runs informationally on pull
  requests; `Swatinem/rust-cache` restores on every branch and saves only from
  `main`, so a pull request cannot poison the shared entry.
- **The MSRV job requests its floor through `RUSTUP_TOOLCHAIN`, not the setup
  action**, because the committed `rust-toolchain.toml` pin (1.97.0) outranks
  what the action selects — the obvious spelling would have silently re-tested
  1.97.0 and left the claim unverified. The job prints `rustc --version` and
  fails if it is not the floor, so the check cannot pass vacuously.
- **Follow-up 2026-09-02 (review finding).** `Swatinem/rust-cache` builds its
  key with `cargo metadata`, run without `--locked`; on a lockfile that has
  drifted from the manifests cargo rewrites it in that step, and every
  `--locked` step after it would verify a lockfile that is not the committed
  one — the gate passing for the wrong reason. Each cache step is now followed
  by `git diff --exit-code -- Cargo.lock`, so the assumption the `--locked`
  flags rest on is asserted rather than trusted.
- Evidence: the floor was verified locally before the job was written —
  `RUSTUP_TOOLCHAIN=1.95.0 cargo check --locked --all-features --all-targets`
  compiles harmonia and its first-party graph clean, so `rust-version = 1.95`
  is a true claim rather than an aspiration.

<a id="harmonia-handoff-line-prose-closure"></a>
## HANDOFF-ARCHIVE-LINE closes on prose

Risk: HARMONIA-HANDOFF-ARCHIVE-LINE closes on a reading of
`docs/atlas-v1-handoffs.md:154`; no committed check tells ticked, dropped or
merged clauses apart, so a careless edit closes it. Evidence: the line holds
three clauses at the basis and the repository has no checker for it.
Re-open: the item is claimed. Owning item: that item.
