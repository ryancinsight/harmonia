# Backlog - harmonia

[Atlas v1 dependency backlog and release checklist](docs/atlas-v1-handoffs.md)


<a id="harmonia-stable-qualification"></a>
## HARMONIA-STABLE-QUALIFICATION — harmonia stable-release qualification [patch] — todo
- priority: verification; milestone: M-consumer-validation; basis: `3f3b0fd49273`.
- Outcome: Prove a real coupling consumer and decide the registry route needed by two dependents. Follow the [release scope](docs/adr/0005-release-scope-1-0.md) and [milestone exits](backlog/milestones.md). See the [proposed decision](docs/adr/0006-registry-graduation.md). Planning targets for `harmonia-coupling` are 0.2.0, then 0.3.0, then 1.0.0. Verification alone can advance the current version. Use Horae Time 0.4.0 for the [verified downstream contract](gap_audit.md#verified-downstream-provider-migration).
- Representative manifest `harmonia-coupling 0.1.4` (library `harmonia`). Target 1.0.0. The current Cargo manifest disables publication.
- [x] [patch] All 91 locked all-feature tests passed at `fcda59e`, including the replicated-interface linear solve, bitwise preservation of four caller slices on rejection, and internal checkpoint replay. Independent transfer-level properties remain in ATLAS-HARMONIA-TRANSFER-004.
- [ ] [minor] Run Ares’s structural partition in a real `PartitionedPair` window and verify its accepted interface. The [Ares coupling suite](https://github.com/ryancinsight/ares/blob/a75eae35688e/crates/ares-coupling/tests/coupling.rs) already passes all six tests with Harmonia `3b164050`, including interface work versus strain energy. Its tests call the structural solve directly.
- [ ] [arch] Review the proposed registry graduation after the consumer proof. Until an authorized, verified archive exists, mark the ares-coupling and cfd-2d publication edges blocked. Qualify the Git contract separately under ADR 0005.
- [ ] [minor] **0.2.0.** Qualify contract proof on pinned source. Apply nonidentity transfer with a known field, force a rejected advance, then compare the restored fields and replayed residual with the pre-step checkpoint. [Source and baseline](gap_audit.md#incremental-release-baseline).
- [ ] [minor] **0.3.0.** Drive an Ares structural partition through PartitionedPair for a complete window. Record both revisions, exchanged traction and displacement, work balance and convergence outcome.
- [x] [patch] Verify Horae Time 0.4.0 through the real consumer and independent dependency resolution. [Executed coverage](gap_audit.md#verified-downstream-provider-migration).
- [ ] [major] **1.0.0-beta.1 → 1.0.0-rc.1 → 1.0.0.** Freeze the supported surface at beta. Build the documented Git distribution from a clean checkout. The separate registry decision and provider receipt govern Ares and CFDrs packaging. Repeat the applicable exits on the exact RC before stable promotion. Attach exact-revision evidence for the local exits and this member’s [Atlas qualification criteria](https://github.com/ryancinsight/atlas/blob/17b0124a7548ad81e817284afc5cb115c1d1bc78/docs/parity/repositories.json). Require complete implementations and passing product-path acceptance for all critical features.

Gap-audit baseline recorded 2026-08-20 at `3d6682f` (detached). Every item below
is DoR-shaped: outcome, scope/non-goals, acceptance oracle, dependencies,
risk/change class, status. Execution ordering lives in `checklist.md`.

Measured baseline at that revision: 1 package, 1647 src LOC, 25 test functions,
3 ADRs, 5 book pages; zero `todo!`/`unimplemented!`/TODO markers, zero
production `unwrap()`, zero `dyn` sites, zero files over 500 lines, zero
type-suffixed identifiers, zero re-export shims.

## Milestone ladder

Release scope: [ADR 0005](docs/adr/0005-release-scope-1-0.md).

<a id="M-contract-proof"></a>
**M-contract-proof** (0.2.0)

- Outcome: coupling contract verification complete for current two-partition API.
- exit: `cargo nextest run --locked --all-features` passes including transaction/error-path coverage for ATLAS-HARMONIA-ERRPATHS-003 and transfer oracle coverage for ATLAS-HARMONIA-TRANSFER-004.
- exit: `cargo test --locked --doc --all-features` passes.
- exit: no open `correctness`/`verification` backlog items assigned to `M-contract-proof`.
- needs: (none)
- Non-goals: nonmatching mesh transfer; new coupling topology.

<a id="M-consumer-validation"></a>
**M-consumer-validation** (0.3.0)

- Outcome: a real consumer validates `Partition<T>` semantics via `PartitionedPair`.
- exit: ATLAS-HARMONIA-CONSUME-005 acceptance oracle satisfied and recorded with named consumer evidence.
- exit: `cargo clippy --locked --all-targets --all-features -- -D warnings` passes.
- needs: M-contract-proof
- Non-goals: editing consumer repositories from harmonia.

<a id="M-1.0"></a>
**M-1.0** (1.0.0)

- Outcome: harmonia 1.0 release-ready under release authority.
- exit: `cargo semver-checks` (release gate configuration) passes for the 1.0 candidate.
- exit: `cargo publish --dry-run --allow-dirty=false` prerequisites satisfied (readiness; actual publish requires release authority and publish flag decision).
- exit: `cargo doc --locked --no-deps --all-features` and `cargo run --locked --example coupled_decay` pass.
- exit: no open `correctness` backlog items.
- needs: M-consumer-validation
- Non-goals: forcing `publish = true` without explicit release/deploy authority.

## ATLAS-HARMONIA-TRANSFER-004 - Non-identity transfer never runs inside the loop [patch] - todo

- milestone: M-contract-proof
- Outcome: the scratch-backed transfer path is exercised end to end, and
  interface transfer carries a conservation or consistency oracle.
- Evidence of the gap: the workspace-contract regression now exercises
  `IndexTransfer` and a scratch-backed replication in coupled linear solves,
  but the transfer-level conservation and constant-field properties below
  still need independent oracles.
- Scope: `tests/`, plus whatever `Transfer<T>` doc obligation the conservation
  statement needs. Conservation-aware *nonmatching-mesh* transfer stays out of
  scope: it needs a mesh, which Harmonia does not own
  (`docs/book/stack_position.md:160`).
- Non-goals: adding a mesh, an interpolation policy, or a second transfer
  family.
- Acceptance oracle: a coupled solve where the two partitions have different
  interface dimensions and a scratch-backed transfer bridges them, converging
  to an independently computed exact interface within a derived bound; plus a
  transfer-level property that a conservative transfer preserves the summed
  quantity to `n * eps` and a consistent one preserves a constant field
  exactly.
- Dependencies: none.
- Risk/change class: `[verification]`, `[patch]`. Effort M.

## ATLAS-HARMONIA-CONSUME-005 - Coupling loop has no consumer [minor] - todo

- milestone: M-consumer-validation
- Outcome: at least one integrator instantiates `PartitionedPair` against a
  real physics partition, so the `Partition<T>` contract is validated by use
  rather than by fixtures.
- Evidence of the gap: `CFDrs` declares Harmonia
  (`repos/CFDrs/Cargo.toml:113`, commit `4931f85b`) but imports only
  `AitkenRelaxation` and `Relaxation`
  (`repos/CFDrs/crates/cfd-2d/src/network/coupled.rs:18`). Ares now implements
  `Partition<T>` for `StructuralPartition` at `a75eae35688e`. Its six coupling
  tests establish solver and interface behavior. A consumer still needs to run
  the coupled solve through `PartitionedPair`. The
  crate's own book names this as the open risk
  (`docs/book/stack_position.md:177`).
- Scope: Harmonia-side only — the contract adjustments a first real migration
  demands, and the ADR recording them. The consumer change is that repository's
  item.
- Non-goals: editing any consumer repository from here.
- Acceptance oracle: a named consumer builds a `PartitionedPair` over its own
  solver, its contract test pins the interface semantics it relies on, and any
  contract change lands here with an ADR revision.
- Dependencies: ATLAS-HARMONIA-REPLAY-001 (a real solver is stateful).
- Risk/change class: `[arch]`, `[minor]`. Effort L.

## ATLAS-HARMONIA-ADRGEN-006 — ADR index names a generator that does not exist [patch] — done 2026-09-02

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

## ATLAS-HARMONIA-GATES-007 — CI gate floor incomplete [patch] — done 2026-09-02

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

## ATLAS-HARMONIA-ALLOWATTR-008 - Test-harness blanket allow [patch] - todo

- milestone: M-contract-proof
- Outcome: the crate's own "no blanket suppressions" floor holds in the test
  tree too.
- Evidence of the gap: `tests/support/mod.rs:1` carries
  `#![allow(dead_code)]` — the only allow site in the repository — covering the
  whole shared fixture module. `Cargo.toml`'s lint table does not enable
  `clippy::allow_attributes`, so nothing drives it toward `#[expect]`.
- Scope: `tests/support/mod.rs` and the `[lints.clippy]` table.
- Non-goals: restructuring the fixture module.
- Acceptance oracle: `clippy::allow_attributes` denied workspace-wide and the
  suppression replaced by per-item `#[expect(dead_code, reason = "...")]`, or
  the unused fixtures deleted; `cargo clippy --all-targets -- -D warnings`
  stays green.
- Dependencies: none.
- Risk/change class: `[pm-hygiene]`, `[patch]`. Effort S.
