# harmonia Atlas v1 release handoffs

Atlas audited [`373e19dc`](https://github.com/ryancinsight/harmonia/commit/373e19dc8bbd90ba37b1dd4a0e7ebedd7c0e2ca6) on 2026-12-02. Default [`373e19dc`](https://github.com/ryancinsight/harmonia/commit/373e19dc8bbd90ba37b1dd4a0e7ebedd7c0e2ca6) matched the audited gitlink. Start with **0.1.4 source → 0.2.x → 0.3.x** and choose exact package candidate numbers through the local release plan.

[Atlas provider and consumer contracts](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/README.md#provider-changes-and-consumer-acceptance) · [Atlas patch sprint checklist](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/sprints.md) · [Full crate dependency inventory](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/dependencies.tsv)

## Dependency backlog

- Incoming gates **F01, F02, F07, F13**. Inspect the actual dependency version, source and activated feature before changing a product path.
- Outgoing gates **F15**. Run two coupled product fixtures, reconcile the existing Git pin, then qualify the distribution decision with Ares Coupling and CFDrs 2D.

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

## Crates at the audited pin

| Package | Version | Publication setting | Local required dependencies |
| --- | --- | --- | --- |
| [`harmonia-coupling`](https://github.com/ryancinsight/harmonia/blob/373e19dc8bbd90ba37b1dd4a0e7ebedd7c0e2ca6/Cargo.toml) | 0.1.4 | publish=false | — |


## F15 registry distribution decision — 2026-12-03

**Selected route (owner authorized):** publish the existing `harmonia-coupling` package to crates.io and retain `harmonia` as its Rust library name. Atlas development overlays remain explicit local integration inputs, not release prerequisites. Do not vendor or duplicate the coupling provider, hide required dependencies behind features, or use a private registry for a public crates.io consumer. [Cargo source normalization](https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html#multiple-locations) does not make an absent registry artifact available.

Evidence: [CFDrs #612](https://github.com/ryancinsight/CFDrs/pull/612) merged with six staged archives and an acyclic 11-package graph; cfd-2d stopped at the missing provider. Both consumers use Harmonia rev `0e2f7f05c359d2fd1404a53a0718e97717b20dee`, while the audit used `373e19dc8bbd90ba37b1dd4a0e7ebedd7c0e2ca6`. Harmonia's current lock selects Athena Git `475a8afc0ae7a8c0ecd8a8f333455d26cb84d36a`; the CFDrs/Ares locks select `2be05424476101edba5ea29e1a4ec22b2a21c929`. Compare actual API/source changes and do not mix Git and registry Athena identities at a trait boundary. The CFDrs/Ares/Athena locks record registry Mnemosyne Memory 0.10.2 checksum `a6b4ad8c809bc1f7e27b606aee09006808039b27a5f33c469c5f82a1bd1f62c7`. Harmonia's current lock records registry Aequitas 0.5.0, Eunomia 0.12.1 and Horae Time 0.4.0. These are lockfile evidence, not fresh registry availability receipts. Live sparse-index access and Cargo execution were unavailable in this review; Athena Core 0.4.0, Athena Leto 0.5.0, Horae Civil Time 0.1.0 and Harmonia name/version must be checked directly before release.

### Candidate manifest migration

Use the next compatible local patch (proposed 0.1.5, contingent on release ledger, name ownership, index and SemVer checks). Preserve every existing alias and feature. If a provider's current registry artifact differs incompatibly from the Git source used in the product, qualify a new provider release and adjust all affected requirements coherently rather than claiming an old release is equivalent.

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

### Release order and evidence gates (all open)

- [ ] Check exact index versions, yanks, ownership, archive checksums and `.cargo_vcs_info.json`; compare Git source against the selected archive. Resolve Athena Core before Athena Leto, and Horae Civil Time independently. Athena Core depends normally on Eunomia; Athena Leto on Core, Eunomia, Leto, Leto Ops and tracing. Athena Leto's Mnemosyne Memory/Arena edges are dev-only. Verify normalized manifests recursively, including target/build/optional edges. Publish only missing or insufficient provider releases after their tests and review; do not republish existing versions.
- [ ] Compare Harmonia's consumer pin and current default, regenerate Cargo.lock with Cargo (not hand edits), inspect source/feature deltas, and run overlay-free formatting, Clippy, all targets/features, default and no-default-feature tests/checks, no-std target checks at declared Rust 1.95 and release toolchain 1.97. Test finite extreme residuals, relaxation and rollback, interval/subcycle balance, and allocation-free workspace reuse. Run both consumers against the exact source candidate before irreversible publication.
- [ ] Run normal `cargo package --locked` and `cargo publish --dry-run --locked`, inspect archive normalized manifest and source SHA; test extracted archive, no local patches. First upload requires appropriately scoped API token per the existing Atlas bootstrap policy; never commit or expose credentials. After index visibility, record checksum and fresh consumer resolution, then configure the established trusted-publishing lane. Do not enable publication before tests and exact-revision review.
- [ ] Adopt Harmonia and Athena registry identities together in CFDrs and Ares, regenerate locks, inspect `cargo metadata --locked --all-features` and `cargo tree -d` / inverse provider trees; no unintended duplicate source IDs. Preserve CFDrs std and Ares no-default behavior.
- [ ] Ares: solid and operator can qualify independently; order solid -> operator -> coupling. Replay actual structural coupled window, work/transfer balance, rejected-step rollback and retry with registry source. CFDrs: preserve #612's path-only validation dev edges, replay six-package stage, then cfd-2d -> cfd-3d -> cfd-validation -> cfd-optim/cfd-python subject to exact normal/build graph. Check real resistance iteration, conservation, restart and failed-step rollback, no allocations or runtime regression. Verify every archive (not merely no-verify packaging). Recompute order from manifests; Python wheel and native device gates remain separate.
- [ ] Record first-publication receipts, exact lock graphs, feature-specific external consumer builds, source SHAs and checksums in Atlas #881 F15 / v0.5.0 and v0.7.1. Keep both registry edges open until those receipts exist; merge/publish only qualified exact heads. No claim of completed release from this planning increment.

