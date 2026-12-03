# Harmonia milestone ladder

[Release scope](../docs/adr/0005-release-scope-1-0.md) ·
[Backlog](../backlog.md) · [Sprint checklist](release-checklist.md)

Package versions below belong to `harmonia-coupling`. Atlas coordination
sprint numbers in the [handoff](../docs/atlas-v1-handoffs.md) apply to the
stack. Milestone promotion requires checked evidence from the selected
default-branch revision and applicable archives.

<a id="M-baseline"></a> **M-baseline** (0.1.6) needs: 0.1.5 registry baseline
- Exit: `cargo metadata --locked --format-version 1` resolves the provider cohort. Record archive checksum, source SHA and Git migration diff. Complete the baseline patch checklist before entering 0.2.x.

<a id="M-contract-proof"></a> **M-contract-proof** (0.2.0) needs: M-baseline
- Exit: `cargo nextest run --locked --all-features` and `cargo test --locked --doc --all-features` pass. Close the independent transfer and transaction/replay proof. Complete the contract patch checklist before entering 0.3.x.

<a id="M-consumer-validation"></a> **M-consumer-validation** (0.3.0) needs: M-contract-proof
- Exit: `cargo clippy --locked --all-targets --all-features -- -D warnings` passes. Demonstrate the Ares structural window against the archive and finish the CFDrs 2D adoption, conservation and restart/rollback patches before entering 0.4.x.

<a id="M-numerics"></a> **M-numerics** (0.4.0) needs: M-consumer-validation
- Exit: `cargo nextest run --locked --all-features` passes on the selected provider cohort. Record the F01/F02/F07/F13 oracles and complete the numerical patch checklist.

<a id="M-performance"></a> **M-performance** (0.5.0) needs: M-numerics
- Exit: `cargo nextest run --locked --release --all-features` passes. Retain the workspace allocation, runtime, size and oracle comparisons against 0.1.5 before promoting the optimized path.

<a id="M-api"></a> **M-api** (0.6.0) needs: M-performance
- Exit: `cargo doc --locked --no-deps --all-features` passes, the public API inventory is reviewed, and transition examples cover implementors and callers.

<a id="M-distribution"></a> **M-distribution** (0.7.0) needs: M-api
- Exit: `cargo check --locked --no-default-features`, `cargo package --locked`, and `cargo publish --dry-run --locked` pass. Complete the platform and independent install checklist.

<a id="M-reliability"></a> **M-reliability** (0.8.0) needs: M-distribution
- Exit: `cargo nextest run --locked --release --all-features` passes. Archive repeated-window, recovery, restart and resource evidence at the qualified revisions.

<a id="M-freeze"></a> **M-freeze** (0.9.0) needs: M-reliability
- Exit: `cargo semver-checks` passes against the explicit baseline with any approved pre-beta migrations recorded. Complete the freeze patches, exact package installs and product reruns before beta.

<a id="M-1.0"></a> **M-1.0** (1.0.0) needs: M-freeze
- Exit: `cargo semver-checks`, `cargo publish --dry-run --locked`, `cargo doc --locked --no-deps --all-features` and `cargo run --locked --example coupled_decay` pass on the candidate. Close correctness items and both F15 handoffs, verify the stable archive, and record release authority and receipts.
