# ADR 0006: Graduate the coupling crate when two downstream packages can consume it

- Status: Proposed
- Date: 2026-11-22
- Class: [arch]

## Context

Harmonia 0.1.4 is source-distributed under [ADR 0005](0005-release-scope-1-0.md). Atlas's crate-order audit reports a required dependency from both `ares-coupling` and `cfd-2d` to this unpublished crate. The existing Git contract provides a compatibility baseline.

## Proposed decision

Version 0.1.5 is the first registry candidate authorized by the publication owner. It permits publication to crates.io and retains the `harmonia` library name. Its lock uses registry Athena Core 0.4.0, Eunomia 0.12.1, Aequitas 0.5.0, and Horae Time 0.4.0. A consumer that passes Athena policies or observers to Harmonia must resolve those types from the same source. Record the package and consumer proofs below before publishing the candidate.

The alternatives are to retain a Git-only stack for these consumers or to move the coupling implementation into them. Git remains viable for source integration and leaves registry packaging unresolved. Moving the loop would duplicate the transaction and replay contract that Harmonia owns.

## Acceptance and handoff

Run a real partition with non-identity transfer, compare exchanged fields and residuals, and verify that a rejected window leaves all four caller-owned slices bit-identical to their inputs. Partition checkpoints govern replay between fixed-point evaluations. A partition can retain its last attempted internal state on return. Verify a clean staged package and compare against the Git API baseline. After authorized publication, bind the archive checksum to the candidate revision. From outside Atlas, resolve ares-coupling and cfd-2d separately against that archive and check their public coupling types agree. A missing registry edge, divergent type identity or failed consumer keeps the affected downstream release blocked.
