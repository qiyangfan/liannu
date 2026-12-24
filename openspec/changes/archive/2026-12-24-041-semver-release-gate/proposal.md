# Proposal

## Why

The `semver-checks` job is conditional on version tags, but `on.push` listens only to `main`, so a tag push never starts the release gate. Its `PASS_SUM == 0` guard also rejects a legitimate major-version comparison where lower-level checks are skipped; cargo-semver-checks 0.52.0 already supports rustdoc JSON formats 60 and 61, so waiting for an upstream release is unnecessary.

## What Changes

- Keep cargo-semver-checks 0.52.0 and Rust 1.98.1.
- Subscribe the workflow to `v*` tag pushes while retaining manual dispatch.
- Remove the zero-pass rejection; preserve `pipefail` so a real cargo-semver-checks failure still fails the job.
- Update stale comments that attribute zero checks to unsupported rustdoc JSON formats.

## Non-goals

- Do not run this release comparison on ordinary main pushes; the release-only gate avoids flagging intentional breaking work before the version tag.
- Do not change the toolchain, semver policy, baseline selection, or package API.
- Do not add or modify a product capability specification; this is CI configuration maintenance, so the change sets `skip_specs: true`.

## Capabilities

### New Capabilities

无。

### Modified Capabilities

无。此 change 只修 CI 触发与退出判据，不改变产品行为契约。

## Impact

- `.github/workflows/ci.yml`：tag 触发器、零 pass 判据及相关注释。
- `cargo-semver-checks` pin 与 Rust 工具链保持不变；无依赖或 API 变更。
