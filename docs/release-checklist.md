# Harmonia release checklist

The release unit is the Cargo package `harmonia-coupling`. Its Rust library
is `harmonia`. The [active backlog](../backlog.md) tracks ownership and
blockers. The [milestone ladder](../backlog/milestones.md) defines promotion gates.

## How to use this checklist

- Each number is an individual sprint and candidate slot. A minor `.0`
  introduces or qualifies its milestone. Patches `.1` through `.9` cover
  compatible repairs, hardening and focused evidence. An evidence-only sprint
  can qualify the previous artifact without a Cargo version bump. For a
  further sprint, add `.10`, `.11`, and so on with a named exit before
  advancing to the next minor. Released Cargo versions stay immutable.
- Run each line's named check and record the version slot, actual package
  version, source SHA, command or CI URL, toolchain, target, features, resolved
  dependency graph and outcome. Where an archive is used, record its checksum
  and VCS SHA. Carry incompatible changes in a reviewed pre-1.0 minor with a
  migration. After 1.0, use SemVer for fixes, additions and breaking changes.
- Historical entries are source/change records. The `0.1.5` index record
  confirms availability. The archive-to-source and downstream acceptance
  receipts have their own unchecked gates.

## Common candidate checks

- [ ] Run `cargo fmt --all -- --check`, `cargo clippy --locked --all-features --all-targets -- -D warnings`, `cargo nextest run --locked --all-features` and `cargo test --locked --doc --all-features`. Verify the committed lock survives CI setup.
- [ ] Run `cargo check --locked --no-default-features` at Rust 1.95 and the release toolchain. Run the supported `no_std + alloc` target and native feature matrix before freeze. Record the actual compiler and targets.
- [ ] Run `cargo doc --locked --no-deps --all-features` with warnings denied and `cargo run --locked --example coupled_decay`. Verify the package documentation and the Atlas board.
- [ ] For release candidates, run blocking `cargo semver-checks` against the documented prior archive or exact Git baseline, then verify `cargo package --locked` and `cargo publish --dry-run --locked`. Build from independently extracted or installed artifacts and preserve exact revision receipts.
- [ ] Run affected product oracles when a public contract, feature, provider source or artifact changes. Check the graph outside Atlas with `cargo metadata --locked`, `cargo tree -d` and inverse trees for shared types. Record Ares and CFDrs results independently. See the [Atlas handoffs](atlas-v1-handoffs.md).

## v0.1.x — Release baseline and first registry handoff

[M-baseline](../backlog/milestones.md#M-baseline)

- **v0.1.0 — Phase 0 scope.** Two-partition Jacobi, typed time, transfer and reusable workspace. Version or tag receipt remains unverified.
- [x] **v0.1.1 — Historical source.** CHANGELOG records scale-safe defect and candidate norms.
- [x] **v0.1.2 — Historical source.** CHANGELOG records compensated Aitken range repair.
- [x] **v0.1.3 — Historical source.** CHANGELOG records workspace/model and transfer-result dimension validation.
- [x] **v0.1.4 — Historical Git line.** CHANGELOG records fixed-relaxation finite-range and rounding repair.
- [x] **v0.1.5 — Registry baseline.** Credit #113 and the registry index entry. Capture the archive checksum and VCS receipt under 0.1.6.
- [x] **v0.1.6 — Release receipt.** Download and hash 0.1.5, inspect its normalized manifest and VCS metadata, and check its exact API against the Git consumer pin. If the baseline qualifies unchanged, this sprint needs only an evidence record.
  The [0.1.6 source candidate](https://github.com/ryancinsight/harmonia/pull/115) consolidates eight buffers into one allocation. The [0.1.5 archive receipt](atlas-v1-handoffs.md#harmonia-015-archive-receipt) records the matching checksum, VCS revision, and extracted builds. The [Git consumer comparison](atlas-v1-handoffs.md#harmonia-015-against-the-git-consumer-pin) records the archive-to-source binding, the unchanged public API and the provider source delta.
- [ ] **v0.1.7 — Provider identity.** Capture lock and feature trees for Ares and CFDrs. Test that their `ConvergencePolicy` and observers share Harmonia’s Athena Core source where used. Capture the Horae Time and Eunomia identities too.
  The [current lock receipt](atlas-v1-handoffs.md#m-baseline-qualification-receipt) records matching provider identities. Consumer-owned guards remain open. Ares [#117](https://github.com/ryancinsight/ares/pull/117) adopted the registry cohort and passed the structural-window test. CFDrs [#614](https://github.com/ryancinsight/CFDrs/pull/614) adopted the registry pair with `std` and verified its workspace archives. The [handoff](atlas-v1-handoffs.md#consumer-registry-evidence) records both migration receipts. This candidate also qualifies the shared norm reduction.
- [x] **v0.1.8 — Performance baseline.** On 0.1.5 measure setup bytes, borrowed and scratch-backed steady-state solves, and rejected/retried windows. Compare construction against the eight-allocation 0.1.5 fixture and verify zero Harmonia allocations during reuse.
  The 0.1.8 candidate prepares shared window timing once. The [workspace baseline](atlas-v1-handoffs.md#coupling-workspace-baseline) records allocation and latency comparisons through the 0.1.9 source. The release-mode test `repeated_window_solves_allocate_nothing_after_workspace_construction` covers source and scratch borrows, including reject/retry.
- [x] **v0.1.9 — Board and gate hygiene.** Resolve ALLOWATTR-008, run Atlas board lint and lock/feature checks, and update the handoff with the archive receipt or its blocker.
  The candidate [resolves the fixture lint item](../gap_audit.md#atlas-harmonia-allowattr-008), stages small fixed-relaxation updates on the stack, and consolidates Aitken history into one allocation. The [qualification receipt](atlas-v1-handoffs.md#m-baseline-qualification-receipt) records the passing board and feature checks and the publish dry-run DNS blocker.
  Use the reusable Atlas lockfile guard in CI. The target for `member_lockfile_copies` is zero.
- [ ] **v0.1.10 — Baseline qualification.** Check v0.1.7 through v0.1.9 at one default-branch revision. Record the slot, package version, source SHA, toolchain and resolved graph. The [milestone](../backlog/milestones.md#M-baseline) names the lock and allocation checks. The [qualification receipt](atlas-v1-handoffs.md#m-baseline-qualification-receipt) records the exact default-branch checks and the three lockfile identities. Downstream guard and release-channel checks remain open under [HARMONIA-LADDER-BASELINE-STANDING](../backlog.md#harmonia-ladder-baseline-standing). Run the release-candidate checks of the [common list](#common-candidate-checks) at the same revision. Publication needs release authority and is outside this slot.

## v0.2.x — Two-partition contract proof

[M-contract-proof](../backlog/milestones.md#M-contract-proof)

- [ ] **v0.2.0 — Contract qualification.** Close the analytical mismatched-dimension transfer and rejected-window replay oracles. Run locked tests and doctests.
  The candidate adds a three-to-two contiguous source transfer and a caller-restored retry test. Run `cargo test --locked --all-features --test workspace_contract matrices::contiguous_three_to_two_transfer_solves_the_analytical_system -- --exact` and `cargo test --locked --all-features --test theorems caller_restored_rejected_window_replays_the_fresh_trace -- --exact`. Record default-branch evidence after M-baseline closes.
  Run `cargo test --locked --release --all-features --test allocation range_workspace_omits_unused_transfer_scratch -- --exact` to verify the allocation size for borrow-only policies.
- [ ] **v0.2.1 — Transfer weights.** Test exact constant-field reproduction and a separately verified weighted-sum balance with a conservative fixture map. Keep replication and arbitrary index maps out of the conservation claim.
- [ ] **v0.2.2 — Transfer boundaries.** Probe invalid indices, wrong result lengths in both directions, empty and mismatched interfaces, and borrowed/scratch path equivalence. Check typed rejection and unchanged inputs.
- [ ] **v0.2.3 — Window failure matrix.** Map current error tests to public variants. Fill gaps for both partitions, transfer, relaxation, invalid time/workspace, nonfinite norms and iteration exhaustion. Check all four caller slices bitwise.
- [ ] **v0.2.4 — Stateful replay.** Let a checkpoint-sensitive partition fail after mutating state. Compare a retry restored by the consumer against a fresh reference, including residuals and final outputs.
- [ ] **v0.2.5 — Time tiling.** Verify 1:1, 1:N and N:M subcycles, common end time, positive child intervals and typed rejection of unrepresentable times against Horae.
- [ ] **v0.2.6 — Numerical boundaries.** Compare finite extrema, subnormals, signed zero and stopping-threshold equality for f32/f64 to independent oracles. Use existing fixed and Aitken range tests as baselines.
- [ ] **v0.2.7 — Field envelopes.** Verify cell-count overflow and invalid spacing, orientation and time. Compile-check typed dimension mismatch and verify the borrowed view is zero-copy.
- [ ] **v0.2.8 — Contract documentation.** Map public errors, observer meaning, restart ownership and scratch lifetimes to executable examples or tests. Include consumer-owned transfer physics and weighting.
- [ ] **v0.2.9 — Contract replay.** Re-run the contract proof on the chosen clean package/source and record the API baseline before product validation.

## v0.3.x — Product evidence and registry adoption

[M-consumer-validation](../backlog/milestones.md#M-consumer-validation)

- [ ] **v0.3.0 — Ares registry adoption.** Port the merged #116 window to the selected archive and verify traction, displacement, residual, four-slice rejection and work versus twice strain energy.
- [ ] **v0.3.1 — Ares repeatability.** Compare consecutive accepted windows and reject/retry to a reference started from the same checkpoint. Keep the test in Ares.
- [ ] **v0.3.2 — Ares packaging.** Build the `ares-coupling` archive from outside Atlas with its registry providers and supported no-default feature configuration. Capture the graph and exact fixture output.
- [ ] **v0.3.3 — CFDrs baseline.** Select a real 2D network fixture that executes Harmonia Aitken through normal `solve_coupled`; retain resistance iterations, residual and mass-flow reference values.
- [ ] **v0.3.4 — CFDrs rollback.** Inject a failed iteration through the product path. Check accepted state and time, then compare resumed outputs and balance to an uninterrupted reference.
- [ ] **v0.3.5 — CFDrs restart.** Reconstruct the accepted checkpoint through the supported product restart path, then compare next-step residual, flow and resistance with a continuous run.
- [ ] **v0.3.6 — CFDrs registry adoption.** Resolve the registry provider cohort with `std`, verify no split public types and rerun the same fixture against the packaged `cfd-2d` closure.
- [ ] **v0.3.7 — Consumer differential.** Compare each product’s accepted fields and convergence with its pinned Git baseline under the same inputs and tolerances. Classify and explain deltas.
- [ ] **v0.3.8 — Downstream publication closure.** Recalculate Ares and CFDrs dependency order from normalized manifests. Verify all archives required by the two consumer proofs.
- [ ] **v0.3.9 — F15 handoff.** Record separate Ares and CFDrs source and archive receipts, test evidence, features and Atlas pin in the F15 record.

## v0.4.x — Numerical behavior and provider qualification

[M-numerics](../backlog/milestones.md#M-numerics)

- [ ] **v0.4.0 — Provider gate.** Record the selected Eunomia, Aequitas, Athena and Horae cohorts and run Harmonia’s F01, F02, F07 and F13 acceptance cases.
- [ ] **v0.4.1 — Scalar semantics.** Run f32/f64 and the existing wrapper-scalar path at Rust 1.95. Check conversion and subnormal behavior where the solver uses it.
- [ ] **v0.4.2 — Typed quantities.** Verify typed time, field shapes and Aequitas dimensional acceptance at exchange boundaries using compile-pass and compile-fail fixtures.
- [ ] **v0.4.3 — Convergence policy.** Compare thresholds, iteration budget, callbacks and nonconvergence reports with the Athena contract, including maximum iterations and nonfinite values.
- [ ] **v0.4.4 — Raw residual.** Construct a small analytical solve where small relaxation weight could mask error. Verify the reported residual and acceptance use the unrelaxed defect.
- [ ] **v0.4.5 — Fixed and full updates.** Compare finite endpoints, near-unit factors and signed-zero outcomes with the existing exact or differential reference.
- [ ] **v0.4.6 — Aitken history.** Check pair-level factor bounds, near-degenerate secants and failed-window history reset across both scalar precisions.
- [ ] **v0.4.7 — Long window sequence.** Exercise heterogeneous subcycles across a sequence of accepted and rejected windows. Verify endpoint continuity and budget bounds.
- [ ] **v0.4.8 — Provider update procedure.** Compare the current and proposed cohorts outside overlays. Require consumer graph alignment and repeat only impacted numerical oracles before adoption.
- [ ] **v0.4.9 — Numerical qualification.** Capture seeds, numerical bounds and source versions. Reject unexplained drift or looser tolerances without an independent error analysis.

## v0.5.x — Allocation, locality and static dispatch

[M-performance](../backlog/milestones.md#M-performance)

- [ ] **v0.5.0 — Performance gate.** Compare exact release-mode builds against 0.1.5 on a fixed host. Record setup bytes and per-window latency for small and large interfaces.
- [ ] **v0.5.1 — Workspace scale.** Measure setup bytes and allocation count on asymmetric dimensions against the eight-buffer model and its declared per-scalar storage.
- [ ] **v0.5.2 — Borrowed transfer.** Profile the identity path and verify the result shares the source region. Measure owned results from consumer implementations separately.
- [ ] **v0.5.3 — Scratch-backed transfer.** Profile index or scratch mapping across unequal interfaces. Compare memory traffic and values before proposing removal of staging copies.
- [ ] **v0.5.4 — Checkpoint cost.** Attribute capture, restore and allocations to each partition; verify replay payload completeness after any measured consumer-side reduction.
- [ ] **v0.5.5 — Hot-path duplication.** Profile pair preparation, evaluation and commit. Consolidate repeated logic only where the numerical and failure-atomicity tests prove equivalence.
- [ ] **v0.5.6 — Monomorphization.** Compare f32/f64 and unequal const-subcycle ratios for generated size and runtime. Keep static dispatch for `Partition`, `Transfer` and relaxation.
- [ ] **v0.5.7 — Acceptance envelope.** Collect repeated latency distributions for success and reject/retry; record host, toolchain, flags, test magnitude and baseline variation.
- [ ] **v0.5.8 — Downstream performance.** Rerun the Ares and CFDrs fixtures. Record product allocations separately from Harmonia workspace reuse and explain any regression.
- [ ] **v0.5.9 — Optimized candidate.** Rerun exact numeric and transaction oracles, with the allocation assertions and a repeatable benchmark receipt for each retained optimization.

## v0.6.x — Supported API and migration

[M-api](../backlog/milestones.md#M-api)

- [ ] **v0.6.0 — API inventory.** Review exported modules, trait implementor obligations, feature flags, typed re-exports and public provider dependencies. Label compatibility commitments.
- [ ] **v0.6.1 — Partition implementors.** Show stateless and stateful implementations, checkpoint ownership, fixed dimension requirements and the rejected-window contract.
- [ ] **v0.6.2 — Transfer implementors.** Give examples for source borrow and scratch borrow with precise dimension and conservation obligations.
- [ ] **v0.6.3 — Relaxation implementors.** Document window reset and full-pair defect order. Verify downstream custom policies compile and produce the documented result.
- [ ] **v0.6.4 — Construction and reuse.** Document model replacement and workspace validity, invalid dimensions and failure reporting through a runnable example.
- [ ] **v0.6.5 — Field interoperability.** Publish a tested geometry and typed field example; pin exact-match semantics for time and geometry.
- [ ] **v0.6.6 — Error and report audit.** Snapshot public enum variants, reports and observer payloads. Plan any incompatible refinement for a reviewed minor before beta.
- [ ] **v0.6.7 — Source migration.** Test dependency aliases and guide the Git-pin to registry transition, including edition, MSRV and shared provider types.
- [ ] **v0.6.8 — API compatibility harness.** Compare source and registry public APIs for standard and no-default configurations. Record expected pre-beta exceptions and migrations.
- [ ] **v0.6.9 — API freeze proposal.** Review the supported API list with Ares and CFDrs and close or explicitly defer post-1.0 enhancements.

## v0.7.x — Supported platforms and distribution

[M-distribution](../backlog/milestones.md#M-distribution)

- [ ] **v0.7.0 — Release rehearsal.** Build from a clean revision, verify `cargo package --locked` and `cargo publish --dry-run --locked`, and retain the extracted archive manifest.
- [ ] **v0.7.1 — Feature matrix.** Build an external consumer with default features and one with `default-features = false`; record activated features using `cargo tree -e features`.
- [ ] **v0.7.2 — No-std promise.** Check an agreed installed target with `alloc` and no `std` at MSRV. Record the target, required allocator and link/build scope.
- [ ] **v0.7.3 — Native targets.** Run locked host acceptance on supported Linux, macOS and Windows lanes claimed for release. Record CPU/toolchain and classify platform deltas.
- [ ] **v0.7.4 — Provider closure.** Verify checksums, yanks, licenses and required normal/build/target edges. Use one compatible source for public provider types.
- [ ] **v0.7.5 — Package docs.** Check packaged licenses, README, examples, rustdoc and book links against the candidate; exercise the installation commands.
- [ ] **v0.7.6 — Release authority.** Verify upload ownership and established publishing workflow. Exercise provenance and post-upload receipt collection with the rehearsal artifact where feasible.
- [ ] **v0.7.7 — Pinned Git parity.** Build the documented Git path in an external project and record source identity and public API parity with the selected archive.
- [ ] **v0.7.8 — Atlas integration.** Check pinned and current-default resolution separately; record which provider manifests and locks were used in each result.
- [ ] **v0.7.9 — Distribution gate.** Submit independent installs and clean Ares/CFDrs resolutions for the candidate. Link the archive and graph receipts in the Atlas ledger.

## v0.8.x — Repeated-window and recovery qualification

[M-reliability](../backlog/milestones.md#M-reliability)

- [ ] **v0.8.0 — Soak protocol.** Freeze deterministic long-run fixtures, reference invariants, failure injection points and release-mode resource budgets.
- [ ] **v0.8.1 — State repeatability.** Compare replay under mixed one-step and multistep partitions to uninterrupted acceptance with identical inputs.
- [ ] **v0.8.2 — Transfer adversaries.** Exercise valid extreme dimensions and invalid shape/content cases at public entry points. Replay documented typed failures.
- [ ] **v0.8.3 — Reuse and rejection.** Alternate accepted and rejected windows on one workspace. Check committed fields, reset history and absence of stale scratch data.
- [ ] **v0.8.4 — Checkpoint lifecycle.** Recreate a CFDrs checkpoint and verify restart continuity across multiple accepted steps against the uninterrupted product run.
- [ ] **v0.8.5 — Cross-platform variance.** Run the same seeded references on selected native targets; explain rounding differences only within the declared analytical bounds.
- [ ] **v0.8.6 — Resource soak.** Track retained workspace memory and allocation counts across many repeated solves; separate consumer checkpoint allocations.
- [ ] **v0.8.7 — Compatibility drill.** Test provider patch updates and a deliberate mixed-source setup, and verify the diagnostics identify mismatches before the release graph is approved.
- [ ] **v0.8.8 — Recovery record.** Rehearse reverting an integration pin and adopting a compatible patch in both products; preserve existing consumers during recovery.
- [ ] **v0.8.9 — Reliability gate.** Archive the long-run results, close correctness defects and rerun impacted consumer tests before promoting the freeze candidate.

## v0.9.x — Freeze and pre-release qualification

[M-freeze](../backlog/milestones.md#M-freeze)

- [ ] **v0.9.0 — Freeze entry.** Choose the final pre-1.0 baselines, exact revisions and provider graph. Review the documented support matrix and deviation list.
- [ ] **v0.9.1 — Release notes.** Draft migration from 0.1.x and the last pre-1.0 line. Include package/library naming, provider source identity and rollback/replay semantics.
- [ ] **v0.9.2 — Proof index.** Link each supported behavior to its executable oracle and last qualified artifact. Identify missing evidence by consumer and target.
- [ ] **v0.9.3 — Compatibility gate.** Run blocking SemVer comparisons over the supported feature sets. Resolve or record reviewed breaking changes with migration examples before beta.
- [ ] **v0.9.4 — Independent installs.** Verify clean external `std` and no-default consumers from the chosen artifacts and capture package/feature/source identities.
- [ ] **v0.9.5 — Product rerun.** Execute the Ares window and CFDrs conservation/restart rollback against the freeze graph. Compare with the recorded F15 reference fixtures.
- [ ] **v0.9.6 — Release engineering.** Verify exact provider versions and source IDs, reproducible dry-run and archive metadata. Confirm docs and package naming.
- [ ] **v0.9.7 — Docs freeze.** Build rustdoc and the book, run examples, and check that public guarantees agree with tests and both consumer records.
- [ ] **v0.9.8 — Final triage.** Close correctness and compatibility blockers; explicitly defer nonessential features. Keep release-blocking jobs required.
- [ ] **v0.9.9 — Beta entry.** Re-run required checks on the chosen exact head and sign off the API, features, MSRV, distribution and consumer baseline.

## v1.0 — stable release and patch policy

[M-1.0](../backlog/milestones.md#M-1.0)

- [ ] **v1.0.0-beta.1 — Freeze.** Freeze API, features, dependency identities, MSRV, platform claims and by-package installation contract against the documented pre-1.0 baseline. Record all approved migration changes.
- [ ] **v1.0.0-rc.1 — Exact candidate.** Run the mandatory jobs and both consumer tests against the exact RC archive on the supported matrix. Any code, manifest, lock or package-content change requires a fresh numbered RC and affected checks.
- [ ] **v1.0.0 — Stable.** Qualify the final stable artifact, compare its contents to the approved RC with the version change accounted for, publish through the authorized route, verify index/checksum/VCS and rerun clean consumer resolution. Record the Atlas pin and both F15 receipts.
- [ ] **v1.0.1 — First compatible repair, when needed.** Add a regression for a confirmed production, numeric, documentation or packaging defect, demonstrate compatibility against 1.0.0 and rerun the affected downstream path.
- [ ] **v1.0.2+ — Subsequent compatible repairs, when needed.** Assign an individual version and acceptance case for each repair or compatible provider update. Preserve public type identity and reproducibility. Route new API to 1.1.0 and breaking API to a major release.
