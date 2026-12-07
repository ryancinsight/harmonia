# harmonia Atlas v1 release handoffs

Atlas audited [`373e19dc`](https://github.com/ryancinsight/harmonia/commit/373e19dc8bbd90ba37b1dd4a0e7ebedd7c0e2ca6) on 2026-12-02. That historical 0.1.4 Git baseline predates the 0.1.5 registry release. Follow the [local checklist](release-checklist.md) for exact crate version slots and archive receipts.

[Atlas provider and consumer contracts](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/README.md#provider-changes-and-consumer-acceptance) · [Atlas patch sprint checklist](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/sprints.md) · [Full crate dependency inventory](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/dependencies.tsv)

## Dependency backlog

- Incoming gates **F01, F02, F07, F13**. Inspect the actual dependency version, source and activated feature before changing a product path.
- Outgoing gates **F15**. Qualify the selected registry archive in Ares Coupling and CFDrs 2D. [Ares #116](https://github.com/ryancinsight/ares/pull/116) supplies the Git-source structural fixture. CFDrs needs coupled-network conservation, rollback and restart evidence.

## Release checklist

- [ ] Select the next local patch or an existing artifact for evidence-only work. Record the source, resolved crate graph and acceptance target for interface work, conservation, rejected step and restart.
- [ ] Close the required incoming gates for the selected crate and run the normal product path. Record native target/device, independent oracle and clean consumer evidence where required.
- [ ] Close the named outgoing handoffs. Record the reviewed artifact or Git revision, consumer lock, enabled feature and acceptance output. Repeat when a dependency or support claim changes.
- [ ] Close the next local minor gate with the compatible provider adoption and publish rehearsal where applicable. Record an individual row for each additional patch sprint and use the local release ledger for the package version.
- [ ] At beta freeze the supported crate, file, binding or application contracts. At RC rerun required consumer and platform paths against the exact release artifacts. Promote the stable line when its local and Atlas handoff exits pass.

## Atlas sprint checkpoints

Use these integration sprint numbers when recording cross-repo evidence. Add the actual local package version, exact revision and target in the same record. The member’s release ladder determines which local patch or minor carries each change.

| Atlas sprint | Deliverable or consumer proof |
| --- | --- |
| [v0.1.2](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/sprints.md#v01x--establish-the-scope-exact-baseline-and-owners) | Check Atlas pin vs local release branch and record any source or manifest drift. |
| [v0.2.1](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/sprints.md#v02x--freeze-the-first-provider-contracts) | Qualify Eunomia subnormal integer powers and scalar layout at the Rust floor (F01). |
| [v0.2.2](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/sprints.md#v02x--freeze-the-first-provider-contracts) | Qualify Aequitas native dimension algebra and affine boundary conversions (F02). |
| [v0.3.2](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/sprints.md#v03x--qualify-numerical-and-scientific-provider-increments) | Prove Athena LSQR/MINRES and rectangular operator contracts on the selected numerical cohort (F07). |
| [v0.3.5](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/sprints.md#v03x--qualify-numerical-and-scientific-provider-increments) | Prove Horae rejection, convergence order and civil/elapsed time boundaries (F13). |
| [v0.5.0](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/sprints.md#v05x--release-the-contracts-currently-holding-downstream-products) | Run a full Harmonia structural window with Ares and a CFDrs 2D restart/rollback replay (F15). |
| [v0.7.1](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/sprints.md#v07x--qualify-cross-product-interoperability-and-distribution) | Dry-run the exact publishable package closure or rebuild the declared Git source from an external checkout. |
| [v0.9.3](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/sprints.md#v09x--prepare-stable-candidates-and-the-graph-freeze) | Compare the supported public API and file compatibility against the local release baseline. |
| [v0.9.4](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/sprints.md#v09x--prepare-stable-candidates-and-the-graph-freeze) | Install the declared artifacts independently and retain consumer feature, version and source evidence. |

## Crate at the audited pin

| Package | Version | Publication setting | Local required dependencies |
| --- | --- | --- | --- |
| [`harmonia-coupling`](https://github.com/ryancinsight/harmonia/blob/373e19dc8bbd90ba37b1dd4a0e7ebedd7c0e2ca6/Cargo.toml) | 0.1.4 | publish=false | — |


## F15 registry distribution and product gates — 2026-12-03

**Selected route (owner authorized):** publish the existing `harmonia-coupling` package to crates.io and retain `harmonia` as its Rust library name. Atlas development overlays remain explicit local integration inputs, not release prerequisites. Do not vendor or duplicate the coupling provider, hide required dependencies behind features, or use a private registry for a public crates.io consumer. [Cargo source normalization](https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html#multiple-locations) does not make an absent registry artifact available.

Pre-migration evidence: [CFDrs #612](https://github.com/ryancinsight/CFDrs/pull/612) merged with six staged archives and an acyclic 11-package graph; cfd-2d stopped at the missing provider. At that audit both consumers used Harmonia rev `0e2f7f05c359d2fd1404a53a0718e97717b20dee`, while the audit used `373e19dc8bbd90ba37b1dd4a0e7ebedd7c0e2ca6`. Harmonia's audited Git lock selected Athena Git `475a8afc0ae7a8c0ecd8a8f333455d26cb84d36a`; the CFDrs/Ares locks then selected `2be05424476101edba5ea29e1a4ec22b2a21c929`. Compare actual API/source changes and do not mix Git and registry Athena identities at a trait boundary. The CFDrs/Ares/Athena locks record registry Mnemosyne Memory 0.10.2 checksum `a6b4ad8c809bc1f7e27b606aee09006808039b27a5f33c469c5f82a1bd1f62c7`. Harmonia's 0.1.5 lock records registry Aequitas 0.5.0, Eunomia 0.12.1 and Horae Time 0.4.0. These are lockfile evidence, not fresh registry availability receipts. The Cargo index now records Harmonia 0.1.5. Verify archive and provider receipts against the chosen cohort before downstream promotion.

### Consumer registry evidence

- [Ares at `2d2069c2`](https://github.com/ryancinsight/ares/blob/2d2069c2051e51827586ebdaabef6c1aa00955c5/Cargo.lock) resolves one registry copy each of `harmonia-coupling 0.1.5`, `athena-core 0.4.0`, `horae-time 0.4.0` and `eunomia 0.12.1`. Its manifest requests Harmonia with default features disabled. The [locked CI run](https://github.com/ryancinsight/ares/actions/runs/47158392009/job/144438662944) passed the structural reject/retry and interface-work test. Standalone archive evidence remains open.
- [CFDrs #614](https://github.com/ryancinsight/CFDrs/pull/614) migrated
  Harmonia 0.1.5 with `std` and Athena Core 0.4.0 to registry sources.
  Its receipt covers the 2D test suite and offline verification of all 11
  workspace archives. The specific coupled-network conservation,
  rollback and restart acceptance cases remain open.

### Harmonia 0.1.5 archive receipt

- The downloaded archive hashes to
  `dc616284b997e0b6d275800d20249c15d579cae1989f33293e22ffb2775ec647`,
  matching the unyanked 0.1.5 Cargo index entry. Its VCS metadata records
  [`d79f9392`](https://github.com/ryancinsight/harmonia/commit/d79f93924d982bea9b441c25b389efb4a66e9a26)
  at the repository root. `Cargo.toml.orig` matches that revision's manifest
  byte for byte. The normalized manifest matches the index feature and
  dependency entries.
- From the extracted archive on arm64 macOS, Rust 1.95 passed
  `cargo check --locked --offline --no-default-features`. Rust 1.97.0
  passed `cargo test --locked --offline --all-features` with 94 tests
  and doctests. Independent consumer acceptance remains a separate checklist
  item; the [Git consumer comparison](#harmonia-015-against-the-git-consumer-pin)
  follows.

### Harmonia 0.1.5 against the Git consumer pin

Before their registry migration both consumers pinned Harmonia Git revision
`0e2f7f05` (package version 0.1.4).
The comparison target is the 0.1.5 archive, whose source revision is `d79f9392`.

- **Archive equals source.** The crates.io archive hashes to the checksum above.
  Every tracked file of `d79f9392` appears in it. Apart from the normalized
  `Cargo.toml` and `.cargo_vcs_info.json`, all 81 files are byte-identical to the
  `d79f9392` blobs, including `Cargo.lock`, and `Cargo.toml.orig` equals the
  tracked manifest. Checked on x86_64 Windows from the archive that Cargo
  fetched, with `cmp` against `git show d79f9392:<path>`.
- **Public API unchanged.** `cargo semver-checks` 0.51.0 on Rust 1.97.0 compared
  `--baseline-rev 0e2f7f05` with `d79f9392`, started outside the stack overlay with
  `--manifest-path` and the shared target directory. Default features and
  `--only-explicit-features` (no `std`) each ran 202 checks: 202 pass, 58 skip,
  no semver update required. The source diff removes only `pub(super)` workspace
  fields, which are not public. Renaming `GridGeometry::value_count` in the
  same setup fails `inherent_method_missing`, so the check detects a removed
  public method.
- **Provider source delta.** The manifest drops the Git `source` of
  `athena-core` and of the Mnemosyne development dependency; version
  requirements stay `0.4.0` and `0.10.2`. The `athena-core 0.4.0` registry
  source is byte-identical to Athena Git `32bea816` (`src/`), the revision in
  Harmonia's 0.1.4 lock and the `athena-core-v0.4.0` tag; the archive records
  the same SHA. Athena Git `2be05424`, selected by the consumer locks, differs
  from `32bea816` only in the `athena-core` manifest version line. Athena Git
  `475a8afc` changes solver files and one `Termination::NonFinite` doc comment;
  neither defines `ConvergencePolicy`, `IterationState` or `IterationObserver`,
  the Athena types Harmonia uses. All three revisions are ancestors of Athena
  `origin/main`. The 0.1.5 manifest lists Mnemosyne only under
  `dev-dependencies`, and `cargo tree -e normal --locked` on the 0.1.9 default
  shows no Mnemosyne, Melinoe or Themis package, so their lock entries moving
  from Git to the registry do not reach the published normal graph.

Limits. The comparison covers API shape and provider source, not behavior:
0.1.5 also refactors the pair window (caller state reused as the snapshot,
validated transfer results passed straight through), which the test suite and
the product acceptance items cover. The comparison does not exercise Ares or
CFDrs. Both consumers already migrated to registry sources before this record;
the comparison confirms rather than gates that move.

### Coupling workspace baseline

A locked arm64 macOS release probe compared the published `0.1.5` archive
linked above with the source at
[`42b307d3`](https://github.com/ryancinsight/harmonia/commit/42b307d3282a3774b1e4735dcf4de7baf3b6d5ee),
whose manifest selects `0.1.9`. Both used Rust 1.97.0, the default `std`
feature, overflow checks, and the same locked providers. The probe ran the
public pair solver with preallocated `f64` state and interface slices,
synthetic linear partitions taking one and three substeps, and 15 iterations
to converge. It compared output bits, iteration counts and bitwise caller
slice preservation after a forced one-iteration rejection.

| Entries per interface | Transfer and window path | 0.1.5 median | 0.1.9 median |
| --- | --- | ---: | ---: |
| 2 | Source borrow | 840 ns | 633 ns |
| 2 | Scratch copy | 895 ns | 687 ns |
| 2 | Scratch copy, reject then retry | 954 ns | 756 ns |
| 1,024 | Source borrow | 352 µs | 198 µs |
| 1,024 | Scratch copy | 355 µs | 200 µs |
| 1,024 | Scratch copy, reject then retry | 377 µs | 211 µs |

The table reports medians over nine interleaved release samples per
configuration. Workspace setup fell from eight allocations to one with the
same heap payload at each size, 128 bytes and 65,536 bytes respectively.
Thread-local counters found zero allocations, reallocations and
deallocations during reuse, including rejection and retry. The runtime
evidence applies to the synthetic fixture. Ares and CFDrs product benchmarks
remain part of their independent handoffs.

### M-baseline qualification receipt

The `0.1.10` qualification slot was checked against Harmonia package
`0.1.9` at
[`3391275e`](https://github.com/ryancinsight/harmonia/commit/3391275e573671a0a4c3e4feac1bdca34b01b7dc).
The exact source passed the [shared lockfile guard and native CI](https://github.com/ryancinsight/harmonia/actions/runs/47393963969).
On arm64 macOS, Rust 1.97.0 passed `cargo metadata --locked --offline
--format-version 1`, the named release allocation test, and `cargo package
--locked --offline`. Rust 1.95 passed `cargo check --locked --offline
--no-default-features`. The local `cargo publish --dry-run --locked` failed
to resolve `index.crates.io`. The same command passed on GitHub-hosted
CI in the [crate archive job](https://github.com/ryancinsight/harmonia/actions/runs/47840064256/job/146701053428).

The locked Harmonia graph contains Aequitas 0.5.0, Athena Core 0.4.0,
Eunomia 0.12.1 and Horae Time 0.4.0 from crates.io. With default features,
the resolved features on Aequitas, Eunomia and Horae Time are `std`.
Athena Core and the development allocator Mnemosyne Memory 0.10.2 have no
resolved features. The only duplicate versions reported by `cargo tree -d`
are `getrandom` and `syn`.

| Exact default-branch lock | SHA-256 |
| --- | --- |
| [Harmonia `3391275e`](https://github.com/ryancinsight/harmonia/blob/3391275e573671a0a4c3e4feac1bdca34b01b7dc/Cargo.lock) | `0f15568338d5407a6fd2dabea14b35fee6191945fb8a64792552ea51509fe6ce` |
| [Ares `95a40a18`](https://github.com/ryancinsight/ares/blob/95a40a180391221a06f0d8193d84f96521eb2bf8/Cargo.lock) | `b77f73ee66a3374fc2eb01bf5154b1230146baae225938d0eace809e15f70859` |
| [CFDrs `96095356`](https://github.com/ryancinsight/CFDrs/blob/9609535671723d520a30783771c71cce6b1a056e/Cargo.lock) | `c5f09dc627e6c410ecdeffee1f3a0d30e678f7d0d2b9767a83825451a19f59b7` |

Both consumers lock Harmonia 0.1.5 and agree on the package version,
registry source and archive checksum for Athena Core, Eunomia and Horae
Time. Ares disables Harmonia's default features and exercises the
structural-window path with Athena Core's policy and observer
([Ares #117](https://github.com/ryancinsight/ares/pull/117)).
CFDrs requests `std` and uses Harmonia's Aitken policy
([CFDrs #614](https://github.com/ryancinsight/CFDrs/pull/614)).
Both consumers now run the shared registry cohort guard on their complete
lockfiles. Their default-branch jobs confirmed the cohort and rejected a
planted second `athena-core` version
([Ares CI](https://github.com/ryancinsight/ares/actions/runs/47858456727/job/146765716115),
[CFDrs CI](https://github.com/ryancinsight/CFDrs/actions/runs/47860321157/job/146772712862)).

### Hosted crate publishing

The [release workflow](https://github.com/ryancinsight/harmonia/blob/main/.github/workflows/rust-release.yml)
handles published GitHub releases at annotated `v<major>.<minor>.<patch>`
tags. It checks that the tag points to a default-branch commit and matches the
manifest version. Archive verification and the Atlas locked-registry SemVer
gate run before the publishing job. Crates.io has a trusted publisher
registration for `ryancinsight/harmonia`, workflow `rust-release.yml`,
environment `crates-io`. The first release through that environment will
verify the short-lived token exchange and registry upload.

### Manifest migration

Harmonia adopted its 0.1.5 registry manifest in [#113](https://github.com/ryancinsight/harmonia/pull/113). The snippets below record the provider change and intended consumer dependency migrations. Qualify a new provider version when the existing archive differs incompatibly from the source used in a product.

```toml
# Harmonia Cargo.toml (candidate; unchanged keys omitted)
[package]
version = "0.1.5"
publish = ["crates-io"]

[lib]
name = "harmonia"

[dependencies]
athena-core = { version = "0.4.0", default-features = false }

[dev-dependencies]
mnemosyne = { package = "mnemosyne-memory", version = "0.10.2", default-features = false }
```

```toml
# CFDrs root [workspace.dependencies]
athena-core = { version = "0.4.0" }
athena-leto = { version = "0.5.0" }
horae-civil-time = { version = "0.1.0", features = ["serde"] }
harmonia = { package = "harmonia-coupling", version = "0.1.5", default-features = false, features = ["std"] }

# Ares root [workspace.dependencies]
athena-core = { version = "0.4.0", default-features = false }
athena-leto = { version = "0.5.0", default-features = false }
harmonia = { package = "harmonia-coupling", version = "0.1.5", default-features = false }
```

### Registry and product evidence gates

- [ ] Check exact index versions, yanks, ownership, archive checksums and `.cargo_vcs_info.json`; compare Git source against the selected archive. Resolve Athena Core before Athena Leto, and Horae Civil Time independently. Athena Core depends normally on Eunomia; Athena Leto on Core, Eunomia, Leto, Leto Ops and tracing. Athena Leto's Mnemosyne Memory/Arena edges are dev-only. Verify normalized manifests recursively, including target/build/optional edges. Publish only missing or insufficient provider releases after their tests and review; do not republish existing versions.
- [ ] Compare Harmonia's consumer pin and current default, regenerate Cargo.lock with Cargo (not hand edits), inspect source/feature deltas, and run overlay-free formatting, Clippy, all targets/features, default and no-default-feature tests/checks, no-std target checks at declared Rust 1.95 and release toolchain 1.97. Test finite extreme residuals, relaxation and rollback, interval/subcycle balance, and allocation-free workspace reuse. Run both consumers against the exact source candidate before irreversible publication.
- [x] Select the stable package and library names and confirm 0.1.5 in the Cargo index. See the [release baseline](../backlog.md#release-baseline).
- [x] Bind the downloaded 0.1.5 archive to its checksum and VCS source. See the [archive receipt](#harmonia-015-archive-receipt).
- [ ] Verify extracted and clean consumer builds. The extracted build passed for 0.1.5. Independent consumer builds remain open.
- [ ] For later candidates, run `cargo package --locked` and `cargo publish --dry-run --locked` through the publishing lane.
- [ ] Adopt Harmonia and Athena registry identities together in CFDrs and Ares, regenerate locks, inspect `cargo metadata --locked --all-features` and `cargo tree -d` / inverse provider trees; no unintended duplicate source IDs. Preserve CFDrs std and Ares no-default behavior.
- [x] Ares: [#116](https://github.com/ryancinsight/ares/pull/116) delivers the structural window, traction/displacement balance, rejection and retry on the Git cohort.
- [ ] Ares: solid and operator can qualify independently; order solid -> operator -> coupling. Retain the passing registry fixture and verify the standalone package outside Atlas. CFDrs: preserve #612's path-only validation dev edges, replay six-package stage, then cfd-2d -> cfd-3d -> cfd-validation -> cfd-optim/cfd-python subject to exact normal/build graph. Check real resistance iteration, conservation, restart and failed-step rollback, no allocations or runtime regression. Verify every archive (not merely no-verify packaging). Recompute order from manifests; Python wheel and native device gates remain separate.
- [ ] Record first-publication receipts, exact lock graphs, feature-specific external consumer builds, source SHAs and checksums in Atlas #881 F15 / v0.5.0 and v0.7.1. Keep downstream gates open until those receipts exist and qualify each exact head independently.

