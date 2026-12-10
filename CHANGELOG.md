# Changelog

## Unreleased

- Native artifact publishing is now immutable and version-aware: the plan
  skips addons whose sidecar already pins every target for the current
  version, existing release assets are reused instead of rebuilt or
  overwritten, sidecar-only pushes no longer re-trigger the build workflow,
  and a scheduled `Verify native artifacts` workflow checks every published
  asset against its sidecar.
- Refreshed the Windows SHA-256 digests to match the assets currently
  published by the previous workflow runs.

## 2026-12-09 — Native prebuilt artifacts

- Added `xfetch-artifacts.json` to every native extension. Each repository owns
  its native artifact workflow and `scripts/native-artifacts.sh`: it builds
  Linux x86_64/aarch64, macOS x86_64/aarch64 and Windows x86_64, publishes one
  `native-<name>-v<version>` release per extension, and pins each target URL +
  SHA-256 in the sidecar.
- Platform builds are independent: one failed or cancelled target no longer
  fails the whole run, and finalize publishes the targets that succeeded.
- Sidecar updates target `main` through the `native-artifacts/sidecars` bot
  pull request because `main` is protected.
- Updated `serde` to 1.0.230 after the 1.0.229 release was yanked.


- aarch64 macOS artifacts are cross-compiled on the Intel macOS runner, so the
  workflow no longer depends on the constrained macOS arm64 hosted runner
  pool. Sidecar PR creation retries transient GitHub API errors and preserves
  previously published targets for the same version when a run is partial.

## 2026-12-03 — API 0.3.2

- `config-roulette` 0.2.1 implements the extension `describe`/`apply`
  operations: `describe` returns the route list as editable resources and
  `apply` can select a concrete route by resource id. The existing random/daily
  behavior is unchanged when no resource is supplied.
- `layout-override` 0.2.1, `theme-sync` 0.1.1 and `wasm-night-mode` 0.2.1
  were updated for the new `ConfigProviderResponse` shape. Unchanged
  extensions keep their previous versions.
- `wasm-lang-labels` 0.2.1 and `wasm-updates-footer` 0.2.1 answer admin
  `describe` requests with their resource list (empty: they own no routes).
- Updated to `xfetch-extension-api` 0.3.2.
- Expanded `.gitignore` for Python/build residue and documented the dev-branch PR workflow.

## 2026-11-19 — theme-sync

- Added `theme-sync`, a sandboxed WebAssembly config provider that applies the
  active equisdots palette to xfetch. It reads `settings.json` and
  `themes/<slug>.jsonc` from a read-only `~/.config` mount, restores colors
  after `config-roulette`, and is a no-op for configs that already define
  colors unless `force` is set.
- Added a checked-in `dist/theme-sync.wasm` so catalog installs do not need a
  Rust toolchain.
- Catalog schema is unchanged; `catalog_version` moves to `1.1.0`.

## 2026-11-06 — SDK 0.3.1 migration

- Updated the workspace to `xfetch-extension-api` 0.3.1.
- SDK dependencies now resolve from crates.io; the temporary git branch is no
  longer required.
- The JSON protocol remains version 1 and the WIT remains
  `xfetch:runtime@0.1.0`.
- Extension code, manifests and catalog versions are unchanged.

## 2026-11-06 — CI and wasm validation

- Added a `Tests` workflow: fmt, clippy, workspace tests and catalog
  verification on pull requests and on main after merge. It does not build or
  publish release artifacts.
- Validated `wasm-night-mode`, `wasm-lang-labels` and `wasm-updates-footer`
  with their native wasm toolchains and runtime checks against xfetch 1.0.3.

## 2026-11-06 — SDK 0.3.0 migration

- Updated the workspace to `xfetch-extension-api` 0.3.0.
- The JSON protocol remains version 1 and the WIT remains
  `xfetch:runtime@0.1.0`.
- Extension code, manifests and catalog versions are unchanged; this is a
  dependency alignment with the core 0.3.0 SDK.

## 2026-11-03 — v1.0.2

Release train v1.0.2 (catalog schema 1, catalog_version 1.0.2).

### Dependency updates

- Updated the workspace lockfile with semver-compatible patches: `serde_json` 1.0.154, `syn` 3.0.9 and `unicode-ident` 1.0.27.
- Updated the security-audit workflow to `actions/checkout` 7.0.1 and the pinned `dtolnay/rust-toolchain` commit.
- No extension code or manifests changed; crate versions remain 0.2.0. The catalog index is unchanged.

### Addon catalog index

- Added root `index.json`, a machine-readable catalog of the five installable extensions (`config-roulette`, `layout-override`, `wasm-night-mode`, `wasm-lang-labels`, `wasm-updates-footer`), consumed by `xfetch extension search`.
- Native Rust extensions publish their Cargo version and description; wasm guests publish the metadata from their adjacent `xfetch-extension.json`, with `guest_runtime` set to `core` or `component`.
- Added `scripts/generate_catalog.py`, a standard-library-only deterministic generator with `--check` support for CI and local verification.
- No extension code or manifests changed. Crate versions remain `0.2.0`.

## 2026-10-24 — Dependency security automation

- Added `.github/workflows/security-audit.yml`: runs `cargo audit` 0.22.2 with `--deny warnings` on push, pull request and a weekly schedule, with actions pinned by commit SHA and no persisted checkout credentials.
- Added weekly Dependabot updates for Cargo dependencies and GitHub Actions (`open-pull-requests-limit: 5`, minor/patch grouped).
- No extension code or assets changed. The current lockfile audits clean (15 crates, 0 vulnerabilities, 0 warnings).

## 2026-09-12 — WebAssembly extensions

- Added `wasm-night-mode` (Rust core module): disables colors outside the daytime window and can switch the palette style.
- Added `wasm-updates-footer` (Go core module): appends the pending package-update count to the footer via allowlisted `checkupdates`/`pacman`.
- Added `wasm-lang-labels` (Python component): localizes module labels from `LANG`/`LC_ALL` without overriding custom labels.
- Added `scripts/ci-wasm.sh` for local builds of all three examples.


## 2026-08-19

### Timeout Standard

- Both extensions wrap their work in `with_timeout` with a 2 s budget; on timeout they exit with an error instead of hanging the config load.
- An extension without a runtime limit is rejected — enforced by CI (`scripts/ci.sh`, `scripts/ci.ps1`, running on Linux, macOS and Windows). PRs must pass CI.
- Requires `xfetch-extension-api` with `with_timeout` (see the `api` repo).

### Extensions (as of 2026-08-19)

- `config-roulette` — picks a config from a routes list (random or daily); `~` expansion fixed on Windows (`USERPROFILE` fallback)
- `layout-override` — overrides layout and/or modules at load time

Each extension has its own CHANGELOG with its specific changes.
