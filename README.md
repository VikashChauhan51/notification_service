# Notification Service

A centralized, multi-tenant notification service built with **Rust**, **Axum**, **Azure Cosmos DB for NoSQL**, and **Azure Service Bus**.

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

### Key technologies

| Component | Technology |
|---|---|
| Language | Rust |
| HTTP framework | Axum |
| Async runtime | Tokio |
| Database | Azure Cosmos DB for NoSQL |
| Messaging | Azure Service Bus |
| Serialization | Serde / JSON |
| Observability | OpenTelemetry |
| Deployment | Azure Container Apps or AKS |
| API format | REST / JSON |
| Error format | RFC 9457 Problem Details |

## 2. Architecture

The solution separates the HTTP API from asynchronous processing workers.

```text
                  Applications / Services
                            |
                            v
                    Notification API
                         (Axum)
                            |
                +-----------+-----------+
                |                       |
                v                       v
          Cosmos DB              API Responses
                |
                v
          Cosmos Change Feed
                |
                v
        Change Feed Publisher
                |
                v
          Azure Service Bus
                |
        +-------+--------+
        |                |
        v                v
 Subscription       Delivery
  Resolver          Dispatcher
        |                |
        v                v
   Cosmos DB        Subscriber Endpoint
                         |
                         v
                   Retry Processing
                         |
                         v
                    Dead Letter
```

### Main components

- **Notification API:** Handles notification creation, retrieval, subscription management, and delivery queries.
- **Change Feed Publisher:** Reads notification changes from Cosmos DB and publishes processing messages to Service Bus.
- **Subscription Resolver:** Identifies active subscriptions matching a notification.
- **Delivery Dispatcher:** Sends notifications to subscriber callback endpoints.
- **Retry Processor:** Handles transient delivery failures and schedules retries.
- **Verification Worker:** Performs callback endpoint verification.
- **Reconciliation Worker:** Detects and recovers incomplete or inconsistent processing.
- **Retention Worker:** Handles expiration and retention policies.

Workers should be independently deployable and scalable.

## 3. Repository Structure

The following is the proposed repository structure. Individual modules and workers can be introduced incrementally.

```text
notification-service/
│
├── src/
│   ├── main.rs
│   ├── app.rs
│   │
│   ├── config/
│   │   └── mod.rs
│   │
│   ├── shared/
│   │   ├── mod.rs
│   │   ├── error.rs
│   │   ├── response.rs
│   │   └── telemetry.rs
│   │
│   ├── health/
│   │   ├── mod.rs
│   │   ├── routes.rs
│   │   └── handlers.rs
│   │
│   ├── notification/
│   │   ├── mod.rs
│   │   ├── routes.rs
│   │   ├── handlers.rs
│   │   ├── models.rs
│   │   ├── operations/
│   │   └── repositories/
│   │
│   └── subscription/
│       ├── mod.rs
│       ├── routes.rs
│       ├── handlers.rs
│       ├── models.rs
│       ├── operations/
│       └── repositories/
│
├── workers/
│   ├── change-feed-publisher/
│   ├── subscription-resolver/
│   ├── delivery-dispatcher/
│   ├── retry-processor/
│   ├── verification-worker/
│   ├── reconciliation-worker/
│   └── retention-worker/
│
├── tests/
│
├── docs/
│   ├── architecture.md
│   ├── database-design.md
│   └── api-specification.md
│
├── .env.example
├── .gitignore
├── Cargo.toml
├── Cargo.lock
└── README.md
```

The API and worker executables can be maintained in a Cargo workspace. The shared domain and infrastructure code should be extracted into reusable crates when the implementation grows.

## 4. Prerequisites

Install the following before starting development:

1. Rust toolchain using `rustup`.
2. Cargo (included with Rust).
3. Visual Studio Code or another Rust-compatible IDE.
4. Rust Analyzer extension for Visual Studio Code.
5. Azure subscription.
6. Azure Cosmos DB for NoSQL account.
7. Azure Service Bus namespace.
8. Azure CLI for managing Azure resources.

Verify the Rust installation:

```bash
rustc --version
cargo --version
rustup --version
```

Install the stable Rust toolchain if it is not already installed:

```bash
rustup toolchain install stable
rustup default stable
rustup component add rustfmt clippy
```

## 5. Create the Rust Project

Create the initial Axum API project:

```bash
cargo new notification-service
cd notification-service
```

Add the initial dependencies:

```bash
cargo add axum
cargo add tokio --features full
cargo add serde --features derive
cargo add serde_json
cargo add tracing
cargo add tracing-subscriber --features env-filter
cargo add thiserror
cargo add anyhow
```

Add additional dependencies as their corresponding features are implemented:

- Cosmos DB client integration.
- Azure Service Bus AMQP integration.
- OpenTelemetry instrumentation.
- Configuration and environment variable handling.
- HTTP client for callback delivery.
- Authentication and authorization.
- Validation and API documentation.

Validate the initial project:

```bash
cargo check
cargo test
cargo run
```

Use the current compatible Rust SDK and crate APIs when implementing Azure integrations. Validate the required Cosmos DB and Service Bus capabilities before committing to a particular integration library.

## 6. Configuration

Keep environment-specific configuration outside the source code.

Create `.env.example`:

```env
APP_NAME=notification-service
APP_ENVIRONMENT=development
APP_HOST=127.0.0.1
APP_PORT=3000

COSMOS_ENDPOINT=
COSMOS_KEY=
COSMOS_DATABASE=notifications

COSMOS_SUBSCRIPTIONS_CONTAINER=subscriptions
COSMOS_NOTIFICATIONS_CONTAINER=notifications
COSMOS_DELIVERIES_CONTAINER=subscription-deliveries

SERVICE_BUS_CONNECTION_STRING=
SERVICE_BUS_NOTIFICATION_COMMANDS_QUEUE=notification-commands
SERVICE_BUS_DELIVERIES_QUEUE=notification-deliveries

OTEL_SERVICE_NAME=Platform.Notification.Api
OTEL_EXPORTER_OTLP_ENDPOINT=
RUST_LOG=info
```

Create a local configuration file:

```bash
cp .env.example .env
```

Populate the values for your development environment.

**Important:**

- Never commit `.env`.
- Never log Cosmos DB keys, connection strings, or callback credentials.
- Use managed identities and Azure-supported secret management in production.
- Do not use production credentials in local development.

## 7. Azure Resource Setup

Create the required Azure resources before running the complete service.

### Step 1: Create Azure Cosmos DB

Create an Azure Cosmos DB account using the NoSQL API.

Create a database:

```text
notifications
```

Create the following containers:

| Container | Partition key hierarchy |
|---|---|
| subscriptions | `/tenantId` → `/source` → `/id` |
| notifications | `/tenantId` → `/source` → `/id` |
| subscription-deliveries | `/tenantId` → `/subscriptionId` → `/id` |

Configure indexing policies according to the database design.

Important considerations:

- Use tenant-scoped queries.
- Use the longest available hierarchical partition-key prefix when querying.
- Include all partition-key values for full logical-partition point reads.
- Exclude large notification payload paths from indexing where appropriate.
- Use Cosmos DB Change Feed to publish notification processing events.
- Use a separate lease container for Change Feed processing.

### Step 2: Create Azure Service Bus

Create an Azure Service Bus namespace.

Create the following queues:

```text
notification-commands
notification-deliveries
```

Enable dead-lettering and configure appropriate message lock durations, retry handling, and queue monitoring.

The exact queue and subscription topology can be refined as the worker implementation is developed.

### Step 3: Configure Azure Identity

For local development, use an appropriate developer identity where supported.

For production:

- Assign managed identities to the API and workers.
- Grant only the required Cosmos DB and Service Bus permissions.
- Avoid shared credentials between independently deployed workloads.
- Keep callback credentials encrypted and separate from application access tokens.

## 8. Run the API Locally

Once the initial Axum application and configuration have been implemented:

```bash
cargo run
```

The default local address is:

```text
http://127.0.0.1:3000
```

Health endpoints:

```http
GET /health
GET /health/live
GET /health/ready
```

The readiness endpoint should verify the dependencies required for the API to serve requests. Liveness should not fail merely because an external dependency is temporarily unavailable.

## 9. API Overview

Base URL:

```text
https://notification.example.com/v1
```

### Notifications

| Method | Endpoint | Purpose |
|---|---|---|
| POST | `/tenants/{tenantId}/subjects/{subjectId}/notifications` | Create notification |
| GET | `/tenants/{tenantId}/subjects/{subjectId}/notifications` | List notifications |
| GET | `/tenants/{tenantId}/subjects/{subjectId}/notifications/{notificationId}` | Get notification |

### Subscriptions

| Method | Endpoint | Purpose |
|---|---|---|
| POST | `/tenants/{tenantId}/subjects/{subjectId}/subscriptions` | Register subscription |
| GET | `/tenants/{tenantId}/subjects/{subjectId}/subscriptions/{subscriptionId}` | Get subscription |
| PATCH | `/tenants/{tenantId}/subjects/{subjectId}/subscriptions/{subscriptionId}` | Update subscription |
| POST | `/tenants/{tenantId}/subjects/{subjectId}/subscriptions/{subscriptionId}/pause` | Pause subscription |
| POST | `/tenants/{tenantId}/subjects/{subjectId}/subscriptions/{subscriptionId}/resume` | Resume subscription |
| DELETE | `/tenants/{tenantId}/subjects/{subjectId}/subscriptions/{subscriptionId}` | Delete subscription |

### Deliveries

| Method | Endpoint | Purpose |
|---|---|---|
| GET | `/tenants/{tenantId}/subjects/{subjectId}/subscriptions/{subscriptionId}/deliveries/{deliveryId}` | Get delivery status |
| POST | `/internal/v1/tenants/{tenantId}/subjects/{subjectId}/subscriptions/{subscriptionId}/deliveries/{deliveryId}/replay` | Replay delivery |

Refer to `docs/api-specification.md` for the complete request and response contracts.

## 10. Development Workflow

Follow this order when implementing the service.

### Phase 1: Project Foundation

- [ ] Create the Rust Cargo workspace.
- [ ] Configure Axum and Tokio.
- [ ] Implement application startup and route registration.
- [ ] Add configuration management.
- [ ] Implement health endpoints.
- [ ] Add structured logging and tracing.
- [ ] Add common error handling and Problem Details responses.

### Phase 2: Cosmos DB Integration

- [ ] Initialize a shared Cosmos DB client.
- [ ] Implement container configuration.
- [ ] Implement subscription repository.
- [ ] Implement notification repository.
- [ ] Implement delivery repository.
- [ ] Add partition-key handling.
- [ ] Add idempotency handling.
- [ ] Test queries and pagination.

### Phase 3: Notification APIs

- [ ] Implement notification creation.
- [ ] Implement notification retrieval.
- [ ] Implement notification listing.
- [ ] Implement filtering and continuation tokens.
- [ ] Implement expiration handling.
- [ ] Add authorization and tenant isolation.

### Phase 4: Subscription Management

- [ ] Implement subscription registration.
- [ ] Implement subscription retrieval and updates.
- [ ] Implement pause and resume.
- [ ] Implement subscription deletion.
- [ ] Implement callback endpoint verification.
- [ ] Implement secure callback credential storage.
- [ ] Add callback URL validation and SSRF protections.

### Phase 5: Asynchronous Processing

- [ ] Implement Cosmos DB Change Feed processing.
- [ ] Implement Change Feed Publisher.
- [ ] Configure Azure Service Bus.
- [ ] Implement Subscription Resolver.
- [ ] Implement Delivery Dispatcher.
- [ ] Implement Retry Processor.
- [ ] Implement dead-letter handling.
- [ ] Implement idempotent message processing.

### Phase 6: Reliability and Production Readiness

- [ ] Implement reconciliation.
- [ ] Implement controlled delivery replay.
- [ ] Implement retention processing.
- [ ] Add distributed tracing.
- [ ] Add metrics and operational dashboards.
- [ ] Configure rate limits and request limits.
- [ ] Perform security testing.
- [ ] Perform load and failure-recovery testing.

## 11. Testing

Run the test suite:

```bash
cargo test
```

Run formatting checks:

```bash
cargo fmt --all -- --check
```

Run static analysis:

```bash
cargo clippy --all-targets --all-features -- -D warnings
```

Testing should cover:

- Domain and business-rule validation.
- API request and response contracts.
- Tenant isolation and authorization.
- Cosmos DB partition-key behavior.
- Idempotency and duplicate message handling.
- Change Feed recovery.
- Service Bus retry and dead-letter processing.
- Callback security and SSRF protection.
- Notification expiration and retention.
- Concurrent delivery processing.

Use integration tests against suitable Cosmos DB and Service Bus test environments. Do not assume an in-memory substitute reproduces their partitioning, Change Feed, locking, or delivery semantics.

## 12. Reliability and Delivery Guarantees

The service uses at-least-once asynchronous processing.

Therefore:

- A notification must not be delivered more than once logically because of duplicate queue messages.
- Delivery processing must be idempotent.
- Delivery records are the source of truth for delivery state.
- Change Feed publishing must tolerate duplicate publication.
- A message must not be acknowledged before its processing has been safely persisted.
- Transient failures should be retried with exponential backoff and jitter.
- Permanently failed deliveries should eventually enter a dead-letter state.
- Pull-based notification access must remain independent of callback delivery success.

The default retry policy is three total attempts, including the initial attempt. The actual policy should be configurable.

## 13. Security Guidelines

- Derive tenant and service identities from trusted authentication context.
- Never trust tenant identifiers supplied by callers without authorization checks.
- Derive producer and subscriber `source` identities from authenticated service identities.
- Keep subscriber callback credentials encrypted.
- Never log access tokens, opaque tokens, or secrets.
- Accept HTTPS callback URLs only.
- Block loopback, private, link-local, multicast, and cloud metadata destinations unless explicitly allowed through a controlled private integration.
- Prevent DNS rebinding and revalidate callback destinations before delivery.
- Do not follow callback redirects.
- Apply request, response, and timeout limits to callback requests.
- Propagate W3C trace context without exposing secrets.

## 14. Observability

Use OpenTelemetry with consistent service naming.

Suggested activity sources:

```text
Platform.Notification.Api
Platform.Notification.Application
Platform.Notification.Infrastructure
Platform.Notification.Worker
Platform.Notification.Delivery
```

Monitor:

- API request latency and error rates.
- Notification creation volume.
- Active subscription count.
- Delivery success and failure rates.
- Retry counts.
- Queue depth and oldest message age.
- Change Feed lag.
- Dead-letter count.
- Cosmos DB request units and throttling.

Avoid using tenant IDs, subject IDs, notification IDs, or other high-cardinality identifiers as metric dimensions.

## 15. Deployment

Deploy the API and background workers as separate container workloads.

Recommended deployment options:

- Azure Container Apps for independently scalable services.
- Azure Kubernetes Service when Kubernetes-level orchestration is required.

Each worker should have:

- Its own container entry point.
- Its own managed identity.
- Independent scaling configuration.
- Health and readiness checks.
- Graceful shutdown handling.
- Bounded concurrency.

Do not deploy background processing as Azure Functions for this architecture.

## 16. Documentation

Keep the detailed design documents under `docs/`:

| Document | Description |
|---|---|
| `architecture.md` | Overall solution architecture and components |
| `database-design.md` | Cosmos DB schema, partition keys, indexing, and queries |
| `api-specification.md` | API routes, payloads, responses, and error contracts |

The README should remain the entry point for developers. Detailed implementation and design decisions belong in their respective documents.

## 17. Scope Boundaries

This service is responsible for:

- In-app notifications.
- Pull-based notification retrieval.
- Subscription management.
- Optional webhook notification delivery.
- Delivery tracking, retry, and replay.

This service is not responsible for:

- Sending emails.
- Sending SMS messages.
- Sending mobile push notifications.
- Managing external email or SMS providers.

Other services can consume notification-related events and handle those delivery channels independently.

---

**Project status:** Architecture and initial implementation plan defined. Features should be marked complete as they are implemented and tested.