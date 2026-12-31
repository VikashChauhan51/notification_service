# Notification Service

A centralized, multi-tenant notification service built with **Rust**, **Axum**, **PostgreSQL**, and **Azure Service Bus**.

The service provides in-app notifications, pull-based notification access, subscription management, and optional webhook delivery to registered subscriber services. It does not directly send email, SMS, or mobile push notifications.

## 1. Overview

The Notification Service is responsible for:

- Creating and storing notifications.
- Providing APIs to retrieve notifications for a subject.
- Managing notification subscriptions.
- Verifying subscriber callback endpoints.
- Resolving eligible subscriptions for new notifications.
- Delivering notifications to subscriber endpoints.
- Retrying failed deliveries and handling dead-lettered messages.
- Maintaining delivery status and operational history.

#TODO

## Subscription persistence

Subscription repository contracts and PostgreSQL persistence are implemented by `packages/infrastructure`. `PostgresSubscriptionRepository::connect_from_env` creates a shared connection pool. Database schema creation, migrations, and rollback are managed externally; the repository does not create tables.

Configure `DATABASE_URL` before connecting. `DATABASE_MAX_CONNECTIONS` is optional and defaults to 10.

The API requires `CALLBACK_TOKEN_ENCRYPTION_KEY`, a standard-Base64-encoded 32-byte key. Callback tokens are encrypted with AES-256-GCM using a fresh random nonce. The tenant ID, subscription ID, and creation timestamp are authenticated as associated data so ciphertext cannot be moved between subscription records. The encoded envelope is stored by infrastructure; the key is never stored in the database. Keep the key stable and do not rotate it without re-encrypting existing tokens.

The API listens on `127.0.0.1:3000` by default; set `API_LISTEN_ADDR` to override it. OTLP export is optional and enabled only when `OTEL_EXPORTER_OTLP_ENDPOINT` is set, so local development does not require a collector.

The VS Code **Debug notification-api** profile builds and launches the API, then opens Swagger UI after the server reports its listening address. Configure `DATABASE_URL` and `CALLBACK_TOKEN_ENCRYPTION_KEY` in the VS Code environment before starting the debug session.

## API endpoints

Business routes require a valid W3C `traceparent` header and are mounted under `/api/v1`:

- `POST /api/v1/tenants/{tenant_id}/subscriptions`
- `GET /api/v1/tenants/{tenant_id}/subscriptions` (optional `page`, `pageSize`, and `search` query parameters)
- `GET /api/v1/tenants/{tenant_id}/subscriptions/{subscription_id}`
- `PATCH /api/v1/tenants/{tenant_id}/subscriptions/{subscription_id}/status`
- `DELETE /api/v1/tenants/{tenant_id}/subscriptions/{subscription_id}`

Health probes (`/health/live`, `/health/ready`), Swagger UI (`/swagger-ui/`), and the OpenAPI document (`/api-docs/openapi.json`) are outside that prefix and do not require `traceparent`. Authentication and authorization are not implemented yet; tenant IDs in URLs are not an authorization boundary.

Ready-to-run VS Code REST Client examples for the health and subscription endpoints are in [`apps/notification-api/http/`](./apps/notification-api/http/).
