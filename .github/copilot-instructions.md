# Copilot instructions

## Workspace architecture

- This is a Cargo workspace with executable applications under `apps/` and reusable crates under `crates/`.
- Keep `apps/api/src/main.rs` limited to process startup, telemetry startup, server lifecycle, and graceful shutdown.
- Use `apps/api/src/bootstrap.rs` as the API composition root: assemble routers, state, dependencies, middleware, and mount business APIs under `/api/v1`.
- Keep API routes and handlers under `apps/api/src/routes/` and `apps/api/src/handlers/`. Put operational probes under `apps/api/src/health/`.
- Keep transport-neutral domain entities and invariants in `crates/domain/`, split by notifications, subscriptions, deliveries, and shared concepts.
- Keep application use cases and module-owned repository traits in `crates/application/`.
- Keep HTTP request, response, and OpenAPI contract types in `crates/contracts/`. These types must not contain persistence or domain behavior.
- Keep provider-specific adapters in `crates/infrastructure/`. Cosmos implementations belong under `crates/infrastructure/src/cosmos/repositories/`.
- Keep configuration types in `crates/configuration/`.
- Build one shared Cosmos client and inject it; do not create a Cosmos client per request or let domain/application code depend on Cosmos SDK types.
- Treat the three Cosmos containers as pre-provisioned infrastructure. Preserve their hierarchical partition-key paths and use the complete key for point reads/writes.
- Application assemblies must inject infrastructure dependencies into application services and routes. Background executables belong in separate `apps/` packages.
- Do not add placeholder business endpoints. Implement real use cases or keep only explicitly temporary stubs covered by focused tests.

## HTTP APIs and documentation

- Mount business routers under `/api/v1`; keep health, Swagger UI (`/swagger-ui/`), and the OpenAPI document (`/api-docs/openapi.json`) outside that prefix.
- Apply shared business-only policies, including `common::middleware::with_required_traceparent`, to registered business routes. Do not apply those policies globally to health or documentation endpoints.
- Keep OpenAPI declarations in `apps/api/src/openapi.rs` and annotate handlers and contract schemas with Utoipa. Document business operations with their full `/api/v1/...` paths so the traceparent modifier can add the required header.
- Preserve the required W3C `traceparent` behavior: missing or invalid values on business endpoints return HTTP 400 Problem Details; health and documentation endpoints remain exempt.
- Return errors using `ProblemDetails` and `CommonHttpError` from `apps/api/src/common/errors.rs`. Use standard defaults where appropriate, and provide safe, user-facing details and stable error codes for actionable validation errors.
- Preserve HTTP status and `application/problem+json` response semantics. Add required response headers when a status requires them, such as `WWW-Authenticate` for 401 responses.

## Logging and telemetry

- Use the existing `tracing` and telemetry infrastructure. Keep logs structured and suitable for later OpenTelemetry logs, traces, and metrics export.
- Never log secrets, credentials, tokens, request/response bodies, raw headers, or query parameter values. Prefer route templates and allowlisted metadata over raw request data.
- Treat callback tokens as protected values before persistence; never store or log plaintext tokens. Do not index arbitrary notification payload fields.
- Serialize Cosmos documents using camelCase fields and UTC timestamps; preserve the agreed status values and required partition-key fields.
- Do not introduce telemetry configuration that makes local development depend on an OpenTelemetry collector.

## Tests and validation

- Keep API integration tests under `apps/api/tests/`, organized by concern. Add crate unit tests beside their owning crate when behavior is crate-local.
- Add focused tests for behavior changes, including route scope, error status/body, traceparent requirements, and repository/domain boundaries where relevant.
- Run `cargo fmt --all -- --check` and the narrowest relevant test command. Run `cargo test --workspace` for shared behavior or workspace/package composition changes.
- Preserve the VS Code CodeLLDB configuration. Debugging the service should build it and open Swagger UI after the server reports its listening address.
