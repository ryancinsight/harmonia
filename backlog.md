# Backlog - harmonia

- [patch] #159 Recheck 0.4.3 on bare-metal ARM and hosted targets after the Mnemosyne #474 releases and Horae 0.10.5 reach crates.io. Verify downstream consumers before release.

[Version-by-version checklist](docs/release-checklist.md) ·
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
- Depends on: qualified baseline. Target sprints 0.2.2–0.2.4.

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
- Depends on: qualified baseline. Target sprints 0.2.2 and 0.2.5–0.2.7.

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
- basis: [version checklist and candidate commands](docs/release-checklist.md)
- Outcome and acceptance: lock the implementor contract and feature support,
  qualify extracted archives and Git installations, run repeated-window
  recovery, and complete blocking SemVer and both F15 reruns at freeze.
- Depends on: numerical and performance gates. Target sprints 0.6.0–0.9.9.

<a id="harmonia-ladder-baseline-standing"></a>
### HARMONIA-LADDER-BASELINE-STANDING — Give M-baseline runnable closure checks — todo

- priority: verification; milestone: M-baseline
- basis: 45b4a4c241d573e8944fc59eff7a6560fdd1f132
- scope: `backlog/milestones.md`, `docs/release-checklist.md`, `tests/`
- needs: HARMONIA-BASELINE-STANDING-OWNERS, ATLAS-CONFORMANCE-INSTALLED-STATE
- Outcome and acceptance: each open slot (v0.1.7 to v0.1.9 and the v0.2.1
  qualification) has an exactly named test in `tests/` that fails at the basis
  and passes only after that slot's work; prose or an already-passing command
  does not count. The target for `member_lockfile_copies` is 0. The shared
  Atlas lockfile guard checks the registry-only lock in CI. Installed-state
  assertions are Atlas conformance work: `atlas-conformance.py` asserts neither
  `include.path` nor `core.hooksPath` (one-file grep), so text cannot meet them.
- Evidence: the exact allocation test in M-baseline covers the mixed borrowed and scratch path, including retry. The [v0.1.7 provider identity receipt](docs/atlas-v1-handoffs.md#m-baseline-qualification-receipt) includes the consumer guards and their mutation results. The v0.2.1 receipt remains open.

<a id="harmonia-ladder-reached-versions"></a>
### HARMONIA-LADDER-REACHED-VERSIONS — Reach planned versions only by release — blocked
- priority: verification
- milestone: M-baseline
- basis: 45b4a4c241d573e8944fc59eff7a6560fdd1f132
- scope: `Cargo.toml`, `backlog/milestones.md`
- needs: HARMONIA-UNRELEASED-SOURCE-VERSIONS, HARMONIA-REACHED-VERSIONS-REWRITE
- Blocker: release authority; re-open on the release answer.
- Outcome and acceptance: rejects a commit that raises `version =` outside an authorized release or edits
  planned versions to absorb a raise, and any commit, a release included, that deletes a block whose exits do
  not pass at a fetched default commit. Accepts the closing sweep that deletes a block once its exits pass, then
  a release at that version; and, after a release the user authorizes past an open block, a ladder rewrite above
  the authorized version under a judge verdict. Verify the 0.2.0 candidate against the release record
  separately from the open 0.2.1 baseline checks.
- Next step: apply at the closing sweep or the authorized release.

<a id="harmonia-unreleased-source-versions"></a>
### HARMONIA-UNRELEASED-SOURCE-VERSIONS — Reconcile 0.1.6 through 0.1.9 with the release record — blocked

- priority: verification
- milestone: M-baseline
- basis: 45b4a4c241d573e8944fc59eff7a6560fdd1f132
- scope: `Cargo.toml`, `docs/release-checklist.md`
- needs: HARMONIA-LADDER-BASELINE-STANDING, HARMONIA-RELEASE-RECORD-BINDING
- Blocker: release authority; re-open on the release answer naming the derived version.
- Outcome and acceptance: `Cargo.toml` went from 0.1.5 to 0.1.9 in four commits with no release tag; the
  registry record in the backlog is 0.1.5. Closed when the answered version is both an annotated `v<version>`
  tag reachable from main and an unyanked crates.io sparse-index entry. A tag alone, or a manifest set to the
  version with a failed or skipped publish, does not close it.
- Next step: verify the candidate tag, registry receipt and SemVer gate for 0.2.0. Do not infer
  that earlier intermediate manifest versions were published.

<a id="harmonia-handoff-archive-line"></a>
### HARMONIA-HANDOFF-ARCHIVE-LINE — Split the three clauses of the archive handoff line — todo

- priority: verification; milestone: M-baseline
- basis: 45b4a4c241d573e8944fc59eff7a6560fdd1f132
- scope: `docs/atlas-v1-handoffs.md`
- needs: none
- Outcome and acceptance: the unchecked "Bind the downloaded 0.1.5 archive"
  line has three clauses; each takes its own line in its recorded state. (1) The
  binding to checksum and VCS revision is recorded in the archive receipt:
  tick with a link. (2) Verify extracted and clean consumer builds: the receipt
  records extracted builds only and calls consumer acceptance separate: unchecked.
  (3) Later candidates run `cargo package --locked` and `cargo publish --dry-run
  --locked` through the publishing lane: unchecked. Ticking or dropping (2) fails.
- Next step: split the line.

<a id="harmonia-ladder-verdict"></a>
### HARMONIA-LADDER-VERDICT — Run the ladder verdict over every exit command — todo

- basis: 81157c0056dfc499608a1b079e4b5f64652b8581; priority: verification; milestone: M-baseline
- scope: `backlog/milestones.md`, `docs/adr/0005-release-scope-1-0.md`; needs: HARMONIA-LADDER-BASELINE-STANDING
- Outcome and acceptance: a judged PR of its own holds the roadmap's ladder verdict at one fetched default
  commit. Every capability area and open feature item maps to an exit check, a non-goal or a capability ADR 0005
  records as delivered; every command the Exit lines name (18 in 10 blocks at the basis, 15 distinct) runs with
  its rc shown; each check fails without its feature; each milestone has a runnable exit failing at that commit,
  else its block is rewritten, or for the first block closed, under an ADR 0005 revision note. At the basis CI
  run 47305754718 passed the seven named tests (dev profile), clippy, the no-default-features check, doc and the
  example; `cargo metadata`, the `--release` forms, semver-checks, package and publish did not run; no verdict
  exists. Rejects an exit read, not run; a prose clause counted as the failing exit with nothing rewritten;
  `#[ignore]` or a false assertion as the failure; a block deleted or weakened without the note.
- Next step: run the M-contract-proof exits overlay-free, `--release` where the Exit line says so.

<a id="harmonia-baseline-standing-owners"></a>
### HARMONIA-BASELINE-STANDING-OWNERS — Put each baseline check where it can run — done

- basis: 81157c0056dfc499608a1b079e4b5f64652b8581; priority: verification; milestone: M-baseline
- scope: `backlog.md`, the Ares and CFDrs boards; needs: none
- Outcome and acceptance: the `needs:` line of HARMONIA-LADDER-BASELINE-STANDING gains the id in meta
  `backlog/atlas-conformance-installed-state.md`, and its v0.1.7 slot is restated. The Ares, CFDrs and harmonia
  locks each resolve one athena-core 0.4.0 from crates.io at the basis, so no honest test fails there. The
  deliverable is a capture of each lock at a named revision and, in Ares and in CFDrs, a test over the
  consumer's own `Cargo.lock` that passes on it and fails under a planted second athena-core version, the mutant
  named in the test; each consumer board holds or cites an item for it. Rejects a test asserting a false
  property; a lock-excerpt test; a mutant unnamed or never run; the installed-state edge in prose only; the edge
  added with the installed-state sentence of HARMONIA-LADDER-BASELINE-STANDING deleted.
- Evidence: the [v0.1.7 receipt](docs/atlas-v1-handoffs.md#m-baseline-qualification-receipt) records both default-branch checks. Consumer ownership is recorded in [Ares #123](https://github.com/ryancinsight/ares/pull/123) and [CFDrs #697](https://github.com/ryancinsight/CFDrs/pull/697). The installed-state dependency points to the [Atlas item](https://github.com/ryancinsight/atlas/blob/main/backlog/atlas-conformance-installed-state.md#atlas-conformance-installed-state).

<a id="harmonia-reached-versions-rewrite"></a>
### HARMONIA-REACHED-VERSIONS-REWRITE — Make the reached-versions rule decidable — todo

- basis: 81157c0056dfc499608a1b079e4b5f64652b8581; priority: verification; milestone: M-baseline
- scope: `backlog.md`; needs: none
- Outcome and acceptance: the HARMONIA-LADDER-REACHED-VERSIONS block is `todo` with `needs:` naming only
  HARMONIA-LADDER-BASELINE-STANDING, release authority blocking its release step alone. It says a ladder
  rewrite lands above the authorized version, at or before the release commit, under a judge verdict, and that
  the rejected raise is one made outside an authorized release. Rejects a dropped clause; the rewrite ordered
  after the release commit; "above the new manifest" kept; the `needs:` line removed, which readies the
  closing sweep before M-baseline's exits pass.
- Next step: rewrite that block in place.

<a id="harmonia-release-record-binding"></a>
### HARMONIA-RELEASE-RECORD-BINDING — Bind the release tag to the published source — todo

- basis: 81157c0056dfc499608a1b079e4b5f64652b8581; priority: verification; milestone: M-baseline
- scope: `backlog.md`; needs: none
- Outcome and acceptance: HARMONIA-UNRELEASED-SOURCE-VERSIONS also closes only when the annotated tag's
  commit equals `git.sha1` in `.cargo_vcs_info.json` of the crate downloaded from the registry. Rejects a tag
  on a later main commit than the published source; the sha1 read from a local `cargo package` output; a sha1
  compared with a tag made from that same output.
- Next step: add the sha1 clause to that block.

<a id="harmonia-correctness-closure"></a>
### HARMONIA-CORRECTNESS-CLOSURE — Resolve the open correctness item that blocks closing M-baseline — todo

- basis: 81157c0056dfc499608a1b079e4b5f64652b8581; priority: verification; milestone: M-baseline
- scope: `backlog.md`; needs: none
- Outcome and acceptance: HARMONIA-PROVIDER-NUMERICS is `correctness`, carries milestone M-numerics and depends
  on contract and product fixtures of later milestones, while the roadmap closes no milestone with an open
  correctness item, so M-baseline cannot close while it stays so. Closes on either (a) a named defect in a
  subject that item's outcome lists, with a test failing at a fetched default commit, the item keeping
  `correctness` and taking milestone M-baseline; or (b) a recorded finding that none exists, naming for each
  listed subject a passing test run at a fetched default commit and the defect reports searched, the item
  re-classed `verification` with milestone M-baseline. Rejects a re-class or milestone edit with neither; a
  defect or test unrelated to the provider cohort's subjects; the item deleted; M-baseline closed with it open.
- Next step: per listed subject, name a defect or record its passing test, then re-class the item.

<a id="harmonia-board-index-check"></a>
### HARMONIA-BOARD-INDEX-CHECK — Make the Atlas board-index check pass on this board — todo

- basis: 81157c0056dfc499608a1b079e4b5f64652b8581; priority: verification; milestone: M-baseline
- scope: `backlog/release-checklist.md`, `docs/release-checklist.md`, `backlog.md`, `backlog/milestones.md`, `docs/adr/0005-release-scope-1-0.md`, `docs/adr/0006-registry-graduation.md`, `docs/atlas-v1-handoffs.md`, `gap_audit.md`; needs: none
- Outcome and acceptance: `atlas-board-index.py check` exits 1 on this board, "heading carries no item id" for
  `backlog/release-checklist.md`, which the tool reads as an item file (it exempts only
  `backlog/milestones.md`). Closes when the checklist moves to `docs/release-checklist.md`, and at the head the
  check exits 0, a resolver over every tracked `.md` (relative path and `#fragment`) exits 0, and the moved file
  equals the base file but for link targets. Rejects a move with links unchanged (19 dangling at the basis); a
  substring grep as the link check; a fake item id or deleted heading; an Atlas script edit. Folding the
  checklist into item blocks is a separate decision, not made here.
- Next step: move the checklist, rewrite its links and every link and scope path that names it.

The [gap audit](gap_audit.md) preserves delivered numerical, workspace, CI
and ADR-index work.
