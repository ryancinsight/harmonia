# ADR 0005: Harmonia release scope for 1.0

- Status: Accepted
- Date: 2026-11-09
- Decision class: [arch]
- Revision: 2026-12-03 - Record the registry baseline, product gates and incremental release ladder.
- Revision: 2026-12-04 - Plan M-baseline at 0.1.10, the qualification slot of the checklist, because Cargo.toml reads 0.1.9 unreleased (no release tag; the registry record in the backlog is 0.1.5) and a planned version the manifest has reached counts as Atlas ladder debt; evidence: `git log -G'^version = ' -- Cargo.toml` and `git tag -l`.

## Context

Harmonia provides Atlas partitioned multiphysics coupling orchestration as
`harmonia-coupling` (Rust library `harmonia`, with `no_std + alloc` support).
Version 0.1.5 establishes the crates.io baseline. The external consumer
checks and archive receipt are tracked by the backlog.

## Decision

The source now targets 0.2.0 for the Horae 0.7 integration. That change
provides no proof of release or milestone completion. Retain the outstanding
baseline checks for 0.2.1 and start contract checks at 0.2.2. The existing
archive and independent review requirements still apply.

Harmonia targets `1.0.0` through the [milestone ladder](../../backlog/milestones.md)
and [individual sprint checklist](../release-checklist.md). The
contract proof starts at 0.2.2 and the product validation series
starts at 0.3.0. Subsequent minor series qualify numerics, performance,
supported API, distribution, repeated-window recovery and the release freeze.
Each promotion uses evidence from the selected default-branch revision and
the required archives. Freeze at beta, qualify the exact RC, then verify
the final stable artifact and both F15 consumer handoffs.

## Scope

In scope for 1.0: partitioned pair coupling contract, workspace/transfer
transaction guarantees, relaxation policies as specified by accepted ADRs, and
consumer-validated partition semantics.

Out of scope for 1.0 (veto points / deferred): conservation-aware nonmatching
mesh transfer (requires mesh ownership Harmonia does not have), additional
coupling topologies beyond the current two-partition model unless backed by a
new ADR and consumer need, and new distribution channels. Use the existing crates.io route as
described in [ADR 0006](0006-registry-graduation.md).

## Alternatives considered

- **Single jump to 1.0:** rejected; open verification gaps (ERRPATHS-003,
  TRANSFER-004) and missing consumer validation leave the contract
  insufficiently evidenced.
- **Feature-first growth:** rejected; verification and consumer proof close
  known contract risk before expansion.

## Consequences

- Backlog items carry `milestone:` assignments; the ladder orders closure.
- The 1.0 milestone blocks on release authority via the filing-sweep `blocked`
  release item when its exit checks pass.
- Any removal/weakening of exit checks requires an ADR revision and judge
  verdict per sprint policy.

## Overturning evidence

- A consumer migration reveals `Partition<T>` contract changes requiring a
  different milestone split.
- Performance or safety evidence requires a bounded contract break recorded as
  `[major]` with migration plan.
