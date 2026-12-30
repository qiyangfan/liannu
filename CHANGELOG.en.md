# Changelog

## 4.0.0 (2026-12-30)

### Added

- Added static analysis entry points for MongoDB, Elasticsearch, Redis, and Milvus, sharing a common evidence envelope across Rust, CLI, Python, Node, WASM, MCP, and HTTP.
- Added HTTP routes for guard, lint, format, and lineage. Guard accepts inline policy, catalog, and principal inputs; lint accepts directory input and migration review; format accepts UTF-8 byte ranges.
- Added workspace configuration discovery and merging, configurable lint rules and thresholds, formatter options, and `liannu schema config`.
- Added catalog-aware Python guard and release methods, plus advisory review.

### Changed

- Changed formatter line breaking for CTE queries to adapt to available space; added automatic newline selection.
- Consolidated the public CLI model and removed legacy facade APIs.
- Moved plan analysis thresholds into the shared `PlanInput` envelope across all entry points and bindings.
- Go and Java decimal coefficients now preserve the full 128-bit contract range. Node and WASM object inputs reject integers that JavaScript cannot represent exactly and direct callers to the text interface.
- Go v4 uses the module path `github.com/qiyangfan/liannu/go/v4`, as required for a Go major version 4 release.
- Updated configuration keys and removed the deprecated `dialect_tier` report field. The report and mapper contract versions are now 3.0.0.

### Deprecated

- No APIs were newly deprecated in this release. The previously deprecated `dialect_tier` field was removed after its retention period.

### Fixed

- Aligned CLI and HTTP lint preprocessing for MySQL `DELIMITER` and routine handling.
- Brought Python model-envelope validation and type stubs into line with the JSON schema.
- Bounded CLI and Python reads for model requests and SQL input.
- Corrected destructive Redis command classification, MongoDB metadata and limit handling, and Milvus empty notes serialization.
- Rejected duplicate JSON object keys consistently across policy, catalog, principal, and HTTP inputs.
- Fixed query-scope resolution, ambiguous column authorization, workload overflow handling, concurrent native handle closing, compressed share-link limits, workspace config boundaries, LSP completion and shutdown behavior, mapper include accounting, and related binding and schema gaps.

### Security

- Ambiguous column references in column-level authorization now fail closed, preventing sensitive columns from bypassing checks.
- Duplicate JSON keys are rejected instead of silently overwriting earlier policy or binding data.
- Internal HTTP guard errors no longer expose implementation details; oversized model and SQL input is bounded during reading.
