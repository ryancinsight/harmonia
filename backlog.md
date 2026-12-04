# Backlog - harmonia

[Version-by-version checklist](backlog/release-checklist.md) ·
[Milestone exits](backlog/milestones.md) ·
[Atlas provider and consumer handoffs](docs/atlas-v1-handoffs.md)

<a id="release-baseline"></a>
## Release baseline — 2026-12-03

Harmonia has one crate, `harmonia-coupling`, with library name `harmonia`.
[Main at 7b532329](https://github.com/ryancinsight/harmonia/tree/7b532329f803926136bc992965afbfd4f82a37b0)
contains `0.1.5`, edition 2024, Rust 1.95, default `std`, and a
`no_std + alloc` library path. [Its CI](https://github.com/ryancinsight/harmonia/actions/runs/47131723908)
passed. The Cargo index records `0.1.5` as unyanked with SHA-256
`dc616284b997e0b6d275800d20249c15d579cae1989f33293e22ffb2775ec647`.
The [archive receipt](docs/atlas-v1-handoffs.md#harmonia-015-archive-receipt) binds
the checksum to the source revision and records the extracted package checks.

[PR #113](https://github.com/ryancinsight/harmonia/pull/113)
moved Athena Core and the development allocator to the registry,
enabled crates.io publication, and reduced the pair workspace from twelve
buffers to eight. The locked provider cohort is Aequitas 0.5.0, Athena Core
0.4.0, Eunomia 0.12.1, Horae Time 0.4.0, and dev-only Mnemosyne Memory
0.10.2. Capture provider identity and features in each external consumer
before replacing its Git pin.

[Ares #116](https://github.com/ryancinsight/ares/pull/116)
delivered the real structural window on the Git cohort. The test exercises
nonidentity traction transfer, bitwise preservation of all four caller
slices on rejection, successful retry and interface work versus twice strain
energy. [Ares CI](https://github.com/ryancinsight/ares/actions/runs/47127957864)
passed on the merge. The product still needs the same proof against the
registry graph. CFDrs 2D uses Harmonia's Aitken policy inside its own coupled
network loop. Qualify the existing product entry point with conservation,
failed-step rollback and restart evidence.

## Active work

<a id="harmonia-stable-qualification"></a>
### HARMONIA-STABLE-QUALIFICATION — Qualify 1.0 — todo

- priority: verification
- milestone: M-1.0
- basis: [release scope](docs/adr/0005-release-scope-1-0.md)
- Outcome and acceptance: promote through beta, RC and stable once the two
  downstream paths, archive receipts, API diff, platform/feature matrix and
  exact-candidate CI pass. Record the artifact, provider graph and Atlas pin.
- Depends on: every milestone in the [ladder](backlog/milestones.md).

The fixture lint item is recorded in the [gap audit](gap_audit.md#atlas-harmonia-allowattr-008).

<a id="atlas-harmonia-transfer-004"></a>
### ATLAS-HARMONIA-TRANSFER-004 — Prove transfer consistency and balance — todo

- priority: verification
- milestone: M-contract-proof
- basis: [workspace tests](tests/workspace_contract.rs)
- Outcome and acceptance: compare a mismatched-dimension coupled solve to an
  independent exact reference. Separately prove constant reproduction and
  weighted conservation for a test-only conservative map with a
  tolerance derived from the floating-point operations before running the test. An arbitrary
  index map has no general conservation guarantee.
- Depends on: qualified baseline. Target sprints 0.2.0–0.2.2.

<a id="atlas-harmonia-errpaths-003"></a>
### ATLAS-HARMONIA-ERRPATHS-003 — Complete the public failure and replay ledger — todo

- priority: verification
- milestone: M-contract-proof
- basis: [error-path tests](tests/theorems/error_paths.rs) and [checkpoint contract](docs/adr/0004-partition-replay-checkpoints.md)
- Outcome and acceptance: credit existing rejection tests and cover unproved
  public failure paths. Check all four caller slices bitwise. Compare replay
  to a checkpoint-based reference. A partition may retain the last attempted
  internal evaluation on return, so consumer rollback tests must exercise
  the consumer's own restoration contract.
- Depends on: qualified baseline. Target sprints 0.2.0 and 0.2.3–0.2.5.

<a id="atlas-harmonia-consume-005"></a>
### ATLAS-HARMONIA-CONSUME-005 — Qualify Ares and CFDrs separately for F15 — todo

- priority: verification
- milestone: M-consumer-validation
- basis: [Atlas handoff and release order](docs/atlas-v1-handoffs.md)
- Outcome and acceptance: rerun the merged Ares source test against the
  selected archive and record its no-default graph. Drive the normal CFDrs
  2D coupled-network entry point and compare conservation, convergence,
  rollback and restart to a continuous run with `std` enabled.
- Depends on: transfer/replay proof and a qualified archive. Ares owns the
  structural fixture and CFDrs owns the coupled network fixture. Close F15
  when both receipts exist. Target sprints 0.3.0–0.3.9.

<a id="harmonia-provider-numerics"></a>
### HARMONIA-PROVIDER-NUMERICS — Certify the selected provider cohort — todo

- priority: correctness
- milestone: M-numerics
- basis: [Atlas F01, F02, F07 and F13](docs/atlas-v1-handoffs.md#dependency-backlog)
- Outcome and acceptance: prove native-scale and subnormal results, typed
  fields and time, convergence and observer behavior, and interval/replay
  behavior with the selected provider versions and feature sets.
- Depends on: contract and product fixtures. Target sprints 0.4.0–0.4.9.

<a id="harmonia-workspace-performance"></a>
### HARMONIA-WORKSPACE-PERFORMANCE — Qualify setup and repeated solve costs — todo

- priority: tightening
- milestone: M-performance
- basis: [allocation tests](tests/allocation.rs) and [codegen equivalence](tests/codegen_equivalence.rs)
- Outcome and acceptance: measure workspace bytes, allocation counts, release
  build size and window latency on symmetric and asymmetric cases, and on
  failure/retry. Preserve the zero-allocation Harmonia-controlled reuse
  path and static dispatch. Attribute partition checkpoint allocations
  to the owning consumer. Require a measured benefit and unchanged oracles
  for each optimization.
- Depends on: 0.1.5 measurements and consumer/numerical proofs. Target
  sprints 0.5.0–0.5.9.
- Early evidence: [0.1.6 candidate](https://github.com/ryancinsight/harmonia/pull/115) reduces setup to one allocation and halves workspace metadata on arm64 macOS. The wider product-performance gate remains open.

<a id="harmonia-api-distribution"></a>
### HARMONIA-API-DISTRIBUTION — Freeze API and qualify artifacts — todo

- priority: verification
- milestone: M-freeze
- basis: [version checklist and candidate commands](backlog/release-checklist.md)
- Outcome and acceptance: lock the implementor contract and feature support,
  qualify extracted archives and Git installations, run repeated-window
  recovery, and complete blocking SemVer and both F15 reruns at freeze.
- Depends on: numerical and performance gates. Target sprints 0.6.0–0.9.9.

<a id="harmonia-ladder-baseline-standing"></a>
### HARMONIA-LADDER-BASELINE-STANDING — Give M-baseline runnable closure checks — todo

- priority: verification
- milestone: M-baseline
- basis: 45b4a4c241d573e8944fc59eff7a6560fdd1f132
- scope: `backlog/milestones.md`, `backlog/release-checklist.md`, `tests/`
- Outcome and acceptance: each open slot (v0.1.7 to v0.1.9 and the v0.1.10
  qualification) has an exactly named test in `tests/` that fails at the basis
  and passes only after that slot's work; prose or an already-passing command
  does not count. The block states a target for `member_lockfile_copies` (1 in
  the Atlas baseline; main clears the row's other counts). Installed-state
  assertions are Atlas conformance work: `atlas-conformance.py` asserts neither
  `include.path` nor `core.hooksPath` (one-file grep), so text cannot meet them.
- Next step: name the v0.1.7 check from the slot text.

<a id="harmonia-ladder-reached-versions"></a>
### HARMONIA-LADDER-REACHED-VERSIONS — Reach planned versions only by release — blocked
- priority: verification
- milestone: M-baseline
- basis: 45b4a4c241d573e8944fc59eff7a6560fdd1f132
- scope: `Cargo.toml`, `backlog/milestones.md`
- needs: HARMONIA-UNRELEASED-SOURCE-VERSIONS
- Blocker: release authority; re-open on the release answer.
- Outcome and acceptance: rejects a commit that raises `version =` outside an authorized release or edits
  planned versions to absorb a raise, and any commit, a release included, that deletes a block whose exits do
  not pass at a fetched default commit. Accepts the closing sweep that deletes a block once its exits pass, then
  a release at that version; and, after a release the user authorizes past an open block, a ladder rewrite above
  the new manifest under a judge verdict. The derived next patch (0.1.10, absent a SemVer break) is M-baseline's
  planned version, so no release can happen before M-baseline closes or the ladder is rewritten.
- Next step: apply at the closing sweep or the authorized release.

<a id="harmonia-unreleased-source-versions"></a>
### HARMONIA-UNRELEASED-SOURCE-VERSIONS — Reconcile 0.1.6 through 0.1.9 with the release record — blocked

- priority: verification
- milestone: M-baseline
- basis: 45b4a4c241d573e8944fc59eff7a6560fdd1f132
- scope: `Cargo.toml`, `backlog/release-checklist.md`
- Blocker: release authority; re-open on the release answer naming the derived version.
- Outcome and acceptance: `Cargo.toml` went from 0.1.5 to 0.1.9 in four commits with no release tag; the
  registry record in the backlog is 0.1.5. Closed when the answered version is both an annotated `v<version>`
  tag reachable from main and an unyanked crates.io sparse-index entry. A tag alone, or a manifest set to the
  version with a failed or skipped publish, does not close it.
- Next step: no release can happen until M-baseline closes or the ladder is rewritten, since the derived patch
  (0.1.10) is its planned version; then run the SemVer gate and release the derived version.

<a id="harmonia-handoff-archive-line"></a>
### HARMONIA-HANDOFF-ARCHIVE-LINE — Split the three clauses of the archive handoff line — todo

- priority: verification
- milestone: M-baseline
- basis: 45b4a4c241d573e8944fc59eff7a6560fdd1f132
- scope: `docs/atlas-v1-handoffs.md`
- Outcome and acceptance: the unchecked "Bind the downloaded 0.1.5 archive"
  line has three clauses; each takes its own line in its recorded state. (1) The
  binding to checksum and VCS revision is recorded in the archive receipt:
  tick with a link. (2) Verify extracted and clean consumer builds: the receipt
  records extracted builds only and calls consumer acceptance separate: unchecked.
  (3) Later candidates run `cargo package --locked` and `cargo publish --dry-run
  --locked` through the publishing lane: unchecked. Ticking or dropping (2) fails.
- Next step: split the line.

<a id="harmonia-ladder-verdict"></a>
### HARMONIA-LADDER-VERDICT — Run the ten exit checks before trusting the ladder — todo

- priority: verification
- milestone: M-baseline
- basis: 81157c0056dfc499608a1b079e4b5f64652b8581
- scope: `backlog/milestones.md`, `docs/adr/0005-release-scope-1-0.md`
- needs: HARMONIA-LADDER-BASELINE-STANDING
- Outcome and acceptance: a judged PR of its own holds a verdict that ran the
  ten exit commands at one fetched default commit, each rc shown, and rewrites
  any milestone whose exits all pass there. The seven exit tests the ladder
  names exist at the basis; no record shows a run. Rejects an exit read, not
  run; a failure made by `#[ignore]`, a missing name or a false assertion; a
  block deleted, weakened or moved without an ADR 0005 revision note.
- Next step: run the M-contract-proof exits overlay-free.

<a id="harmonia-baseline-standing-owners"></a>
### HARMONIA-BASELINE-STANDING-OWNERS — Put each baseline check where it can run — todo

- priority: verification
- milestone: M-baseline
- basis: 81157c0056dfc499608a1b079e4b5f64652b8581
- scope: `backlog.md`
- needs: none
- Outcome and acceptance: HARMONIA-LADDER-BASELINE-STANDING carries a `needs:`
  line naming the id in meta `backlog/atlas-conformance-installed-state.md`, and
  its v0.1.7 check is a test in Ares and one in CFDrs reading the consumer's own
  `Cargo.lock` at a named revision, failing at the basis; harmonia `tests/` cannot
  see those graphs. Rejects the id in prose only; the installed-state sentence
  deleted; a harmonia test over a committed lock excerpt, which passes at basis.
- Next step: add the `needs:` line, then hand the two consumer checks to their boards.

<a id="harmonia-reached-versions-rewrite"></a>
### HARMONIA-REACHED-VERSIONS-REWRITE — Make the reached-versions rule decidable — todo

- priority: verification
- milestone: M-baseline
- basis: 81157c0056dfc499608a1b079e4b5f64652b8581
- scope: `backlog.md`
- needs: none
- Outcome and acceptance: HARMONIA-LADDER-REACHED-VERSIONS is `todo` with
  `needs:` HARMONIA-LADDER-BASELINE-STANDING, not the release item; release
  authority blocks its release step only. It says a ladder rewrite lands at or
  before the release commit, and that the rejected raise is one made outside an
  authorized release. Rejects a dropped clause; release-then-rewrite order;
  the `needs:` line removed, which readies the closing sweep too early.
- Next step: rewrite that block in 15 lines of 90 columns, a blank after its heading.

<a id="harmonia-release-record-binding"></a>
### HARMONIA-RELEASE-RECORD-BINDING — Bind the release tag to the published source — todo

- priority: verification
- milestone: M-baseline
- basis: 81157c0056dfc499608a1b079e4b5f64652b8581
- scope: `backlog.md`
- needs: none
- Outcome and acceptance: HARMONIA-UNRELEASED-SOURCE-VERSIONS also closes only
  when the annotated tag's commit equals `git.sha1` in `.cargo_vcs_info.json` of
  the registry-downloaded crate, and wraps within 90 columns. It and
  HARMONIA-HANDOFF-ARCHIVE-LINE carry `needs:` lines. Rejects a tag on a later
  main commit than the published source; the sha1 read from a local `cargo
  package` output; a `needs:` line left off either block.
- Next step: add the sha1 clause, the two `needs:` lines and the wrap.

The [gap audit](gap_audit.md) preserves delivered numerical, workspace, CI
and ADR-index work.
