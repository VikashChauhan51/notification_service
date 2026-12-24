# Copilot instructions

## Architecture

- Keep `src/main.rs` focused on process startup, server lifecycle, and shutdown.
- Use `src/app.rs` as the composition root: assemble routers, inject shared state and dependencies, apply global middleware, and mount business APIs under `/api/v1`.
- Put reusable technical infrastructure in `src/common` (errors, middleware, telemetry, and metrics). Keep business rules out of `common`.
- Keep provider-specific adapters under `src/infrastructure` (for example, Cosmos DB client and repository implementations).
- Keep operational probes in `src/health`. Health endpoints are unversioned and must not require business API headers.
- Put each business domain under `src/modules/<domain>` (for example, `src/modules/notifications`). Keep its routes, handlers, models, and domain logic together.
- Keep repository traits close to the business module that owns the data; implement Cosmos-specific repositories under `src/infrastructure/cosmos`.
- Build one shared Cosmos client and inject it; do not create a client per request or let business logic depend on Cosmos SDK types.
- Treat the three Cosmos containers as pre-provisioned infrastructure. Preserve their configured hierarchical partition-key paths and use the complete key for point reads/writes.
- Business modules must not construct their own infrastructure dependencies. Assemble dependencies in `app.rs` and pass them into module routers or state.
- Do not add placeholder business endpoints. Keep each module's router separate and compose it in `app.rs`.

## HTTP APIs and documentation

- Mount business routers under `/api/v1`; keep health, Swagger UI (`/swagger-ui/`), and the OpenAPI document (`/api-docs/openapi.json`) outside that prefix.
- Apply shared business-only policies, including `common::middleware::with_required_traceparent`, to registered business routes. Do not apply those policies globally to health or documentation endpoints.
- Keep OpenAPI declarations in `src/openapi.rs` and annotate handlers and schemas with Utoipa. Document business operations with their full `/api/v1/...` paths so the traceparent modifier can add the required header.
- Preserve the required W3C `traceparent` behavior: missing or invalid values on business endpoints return HTTP 400 Problem Details; health and documentation endpoints remain exempt.
- Return errors using `ProblemDetails` and `CommonHttpError` from `common::errors`. Use standard defaults where appropriate, and provide safe, user-facing details and stable error codes for actionable validation errors.
- Preserve HTTP status and `application/problem+json` response semantics. Add required response headers when a status requires them, such as `WWW-Authenticate` for 401 responses.

## Logging and telemetry

- Use the existing `tracing` and telemetry infrastructure. Keep logs structured and suitable for later OpenTelemetry logs, traces, and metrics export.
- Never log secrets, credentials, tokens, request/response bodies, raw headers, or query parameter values. Prefer route templates and allowlisted metadata over raw request data.
- Treat callback tokens as protected values before persistence; never store or log plaintext tokens. Do not index arbitrary notification payload fields.
- Serialize Cosmos documents using camelCase fields and UTC timestamps; preserve the agreed status values and required partition-key fields.
- Do not introduce telemetry configuration that makes local development depend on an OpenTelemetry collector.

## Tests and validation

- Keep tests outside `src`, organized under `tests` by concern. Follow the existing integration-test entrypoint pattern when placing tests in nested folders.
- Add focused tests for behavior changes, including route scope, error status/body, and traceparent requirements where relevant.
- Run `cargo fmt --check` and the narrowest relevant test command; run `cargo test` when changes affect shared behavior or route composition.
- Preserve the VS Code CodeLLDB configuration. Debugging the service should build it and open Swagger UI after the server reports its listening address.
