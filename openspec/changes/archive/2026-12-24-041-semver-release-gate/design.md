# Design

## Context

See proposal.md - Why. The workflow already limits this gate to version tags or manual dispatch and uses `set -o pipefail`; only the event subscription and the pass-count rejection need correction. Version 0.52.0 enables rustdoc adapters for formats 60 and 61, while a major-version comparison may legitimately report no passing lower-level checks.

## Goals / Non-Goals

**Goals:**

- Make tag pushes reach the existing release-only job.
- Treat cargo-semver-checks' process result as authoritative without rejecting a legitimate zero-pass comparison.

**Non-Goals:**

- Change how the baseline tag or crate set is selected.
- Run the job on main pushes or alter release version policy.

## Decisions

1. Add `v*` under `on.push.tags`; keep `workflow_dispatch` and the current job condition. This wires the intended event without exposing ordinary main pushes to the release comparison.
2. Remove the `PASS_SUM == 0` rejection and its rustdoc-format explanation. A zero pass count can result from the deliberate major-version baseline; parsing support is present in the pinned tool. Keep `pipefail` so a real checker error continues to fail through `tee`.
3. Keep cargo-semver-checks 0.52.0 and Rust 1.98.1. A dependency or toolchain bump adds no value for this defect and would broaden the change.

## Risks / Trade-offs

- **[Risk] A future tool version could again skip checks while exiting successfully** → recheck its rustdoc adapter support whenever the pin changes; do not reinstate a pass-count-only guard.
- **[Trade-off] Main pushes do not exercise the release gate** → preserve the established policy that only version tags and manual dispatch run this comparison.

## Migration Plan

No data migration is needed. The change only alters workflow event configuration and one shell guard; revert those two edits to roll back.
