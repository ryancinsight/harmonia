# ADR 0006: Graduate the coupling crate when two downstream packages can consume it

- Status: Accepted
- Date: 2026-11-22
- Revision: 2026-12-03 - Record the authorized registry route and separate product qualification.
- Class: [arch]

## Context

The 0.1.4 Git line provided the dependency for `ares-coupling` and `cfd-2d`.
A fresh registry build of either package required a Harmonia archive and
a compatible set of provider types.

## Decision

Publish `harmonia-coupling` on crates.io with the Rust library name
`harmonia`. The package change shipped in
[PR #113](https://github.com/ryancinsight/harmonia/pull/113) and 0.1.5 is
registered. The 0.1.5 lock selects registry Athena Core 0.4.0, Eunomia
0.12.1, Aequitas 0.5.0 and Horae Time 0.4.0. Consumers that pass Athena
policies or observers must resolve the same Athena source. The Git line
provides migration and compatibility evidence. Keeping distribution
Git-only would block clean registry resolution. Moving the loop into
domain crates would duplicate Harmonia's coupling contract.

## Acceptance and handoff

Bind the downloaded archive to its index checksum and VCS revision.
[Ares #116](https://github.com/ryancinsight/ares/pull/116) provides the
structural-window source evidence. Repeat it on the registry graph. Run
CFDrs's normal coupled-network path for balance, failed-step rollback and
restart on its registry graph. Harmonia preserves the four caller-owned
slices on a rejected window. Partition checkpoints govern replay between
evaluations, and a partition may retain its last attempted internal state
on return. Each consumer owns restoration beyond that boundary.

An unresolved registry edge, divergent public provider types or failed
consumer test blocks the affected downstream release. Track each result in
the [sprint checklist](../../backlog/release-checklist.md) and
[Atlas handoff](../atlas-v1-handoffs.md).
