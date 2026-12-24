# Design

## Context

See proposal.md - Why. `liannu-server::app` currently registers SQL routes for check, analyze, interpret, explain and workload, plus the four non-SQL routes from 036; it has no guard, lint, format or lineage handler. `liannu-cli::Command` already has Guard, Format and Lineage variants but no Lint variant. Guard currently has no principal arguments, Lineage has no catalog argument, and Format lacks the range arguments described by its existing CLI contract. MCP already computes lint advisories through `Engine::analyze_with_options`, and its format tool uses `liannu::format_report`; the core engine and formatter expose the needed catalog-aware analysis and formatter report types.

The HTTP sidecar and CLI are separate crates, so parity must come from shared core operations and serializers rather than routing an HTTP request through CLI file-reading code. HTTP inputs must remain self-contained JSON; policy, catalog and principal values must never become filesystem paths.

## Goals / Non-Goals

**Goals:**

- Make each of the four routes a stateless JSON adapter over the same core operation used by the CLI.
- Keep report outcomes separate from HTTP transport errors: completed PASS, BLOCKED or ERROR results are JSON results; malformed request shapes are client errors.
- Reuse core report types and canonical serializers wherever available, with byte-for-byte route/CLI regression checks.
- Bring only the CLI input/output pieces required by the existing route-parity contract into alignment with their existing capability specifications.

**Non-Goals:**

- Redesign the existing sidecar, its lifecycle, rate limiting, metrics or unrelated routes.
- Add database connectivity, SQL execution, file access from HTTP requests, new dependencies or new policy semantics.
- Change any published JSON contract or the existing capability requirements.

## Decisions

### D1. Keep this as an implementation-only change

The main `http-sidecar`, `guard-cli`, `lint-cli`, `formatter-cli` and `lineage` specifications already state the required behavior. The change will set `skip_specs: true`; a duplicate delta would create a second source for the same requirements. Implementation and acceptance tests will cite those existing specs and ADR-0041, ADR-0005 and ADR-0028.

### D2. Map JSON request fields to one CLI operation invocation

Every request carries `dialect` and `sql` where the operation is SQL-based. Operation-specific values use the same meanings as the CLI flags. `/v1/guard` accepts policy, catalog and principal as inline JSON objects, with the row filter in the existing CLI syntax; `/v1/lint` accepts the migration profile; `/v1/format` accepts the byte range when supplied; `/v1/lineage` accepts an inline catalog. The lint failure threshold remains CLI-only because it controls the process exit code; HTTP lint returns the canonical analysis report with HTTP 200. No route accepts a file path. Unknown or malformed fields return HTTP 400 with a stable English error body.

The lint route represents one SQL input, matching a CLI invocation on standard input or one file. Multi-file sorting and partial file-read failures remain CLI-only because HTTP has no filesystem inputs.

### D3. Share core evaluation and serialization, not CLI file I/O

CLI and HTTP will independently normalize their inputs and call the same core APIs. Guard uses the same policy, subject-binding and catalog validation before `Engine::guard_with_principal`, `guard_with_catalog` or `release_with_catalog`. Lint uses `Engine::analyze_with_options` and emits the canonical analysis object including advisories, keeping lint exit policy separate from the security verdict; CLI and HTTP report outcomes remain byte-identical. Format uses the core range formatter and preserves the published CLI per-statement JSON envelope; lineage uses catalog-aware analysis and the `LineageOutput` JSON serializer.

For guard, lint and lineage, JSON-mode CLI output and HTTP response bodies will use the same report representation. HTTP handlers will write canonical serialized text directly and will not convert reports through `serde_json::Value`, which could reorder fields. The lint CLI will retain a human-readable default and add a JSON mode for the route parity assertion.

Format preserves the published `formatter-cli` JSON contract: one record per statement with its index, status, original byte offsets, and formatted text or passthrough reason. `FormatReport` is a whole-call API result and has a different shape, so route parity compares the complete HTTP body with the CLI's per-statement JSON bytes. This change does not redefine either contract.

### D4. Preserve the sidecar's result/error boundary

A request that reaches a core operation returns HTTP 200 with its report even when that report says BLOCKED or ERROR. Invalid JSON, invalid field types, an unknown dialect, malformed inline policy/catalog/principal, or invalid format ranges return HTTP 400. The existing 1 MiB request-body cap continues to return 413. The handlers never execute SQL.

### D5. Test parity at the serialized boundary

For each route, tests will construct the equivalent CLI input and compare the JSON payload bytes, including pass and non-pass report outcomes. Focused cases will also cover inline guard inputs, lint failure-line/profile behavior, range-limited formatting with unchanged outside bytes, catalog-aware lineage, malformed requests and deterministic repeated calls. Existing routes and non-SQL route tests remain independent.

## Risks / Trade-offs

- **[Risk] CLI and HTTP adapters can drift while still calling the same core API** → compare complete serialized bytes for equivalent inputs, not selected fields.
- **[Risk] A principal or catalog object could be accidentally interpreted as a path** → use typed inline JSON parsing and reject non-object shapes before evaluation; HTTP DTOs contain no path fields.
- **[Risk] Range formatting may alter text outside the selected statement** → preserve the original byte slices outside the selected range and test multi-byte UTF-8 boundaries and adjacent statements.
- **[Trade-off] HTTP lint handles one SQL input per request while CLI supports multiple files** → this keeps the service stateless and avoids filesystem semantics; CLI multi-file behavior remains covered by CLI tests.

## Migration Plan

The route additions are additive. Add the CLI conformance needed for parity, then register the handlers and tests, and update `docs/capabilities.md`. Existing callers and routes require no migration. Rollback is removal of the four route registrations and the corresponding additive CLI surface; no persisted state or data migration is involved.
