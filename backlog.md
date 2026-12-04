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

<a id="harmonia-registry-receipt"></a>
### HARMONIA-REGISTRY-RECEIPT — Verify the published baseline — todo

- priority: verification
- milestone: M-baseline
- basis: [registry handoff](docs/adr/0006-registry-graduation.md)
- Outcome and acceptance: bind the 0.1.5 archive and normalized manifest
  to the index checksum and VCS revision. Compare the package with the
  [consumer Git baseline](https://github.com/ryancinsight/harmonia/tree/0e2f7f05c359d2fd1404a53a0718e97717b20dee) and identify any
  public API or provider source change before migrating consumer locks.
- Depends on: index visibility, which is recorded above. Reuse 0.1.5 for
  evidence-only work if it qualifies.

<a id="atlas-harmonia-allowattr-008"></a>
### ATLAS-HARMONIA-ALLOWATTR-008 — Scope test fixture lint handling — done

- priority: tightening
- milestone: M-baseline
- basis: [fixture module](tests/support/mod.rs)
- Outcome and acceptance: remove the blanket dead-code allowance by
  eliminating unused fixtures or using justified local expectations. Verify
  the target feature combinations under the repository Clippy floor.
- The shared fixture has no blanket dead-code allowance. The 0.1.9 candidate
  passes locked all-target, all-feature Clippy with warnings denied.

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

The [gap audit](gap_audit.md) preserves delivered numerical, workspace, CI
and ADR-index work.
