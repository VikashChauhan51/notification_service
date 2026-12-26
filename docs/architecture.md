# Architecture

## Workspace layout

- `apps/api`: Axum HTTP application, composition root, routes, handlers, health probes, middleware, and OpenAPI.
- `apps/change-feed-publisher`: Change-feed publishing worker.
- `apps/delivery-worker`: Notification delivery and retry worker.
- `crates/domain`: Transport-independent entities, value objects, statuses, and domain invariants.
- `crates/application`: Use cases and module-owned repository contracts.
- `crates/contracts`: HTTP request, response, and shared API schema types.
- `crates/infrastructure`: Cosmos DB, messaging, HTTP callbacks, authentication, and observability adapters.
- `crates/configuration`: Environment and application configuration.

## Dependency direction

The API depends on contracts, application, domain, configuration, and infrastructure. Infrastructure implements repository contracts owned by the application crate. Domain and application code must not import Axum or Azure SDK types.

## API composition

`apps/api/src/main.rs` owns process lifecycle only. `apps/api/src/bootstrap.rs` assembles routers and middleware. Business routes are mounted below `/api/v1`; health and documentation routes remain outside that prefix.

## Persistence

Cosmos DB repository implementations use the complete hierarchical partition key for point operations. Cosmos documents are infrastructure concerns and must not leak Azure SDK types into domain or application code.
