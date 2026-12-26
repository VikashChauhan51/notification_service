# Centralized Notification Service

The implementation is organized as a Cargo workspace. The HTTP application is in `apps/api`, while reusable domain, application, contracts, infrastructure, and configuration code is in `crates/`. See [architecture.md](architecture.md) and [api-specification.md](api-specification.md) for focused workspace and API references.

## Solution Architecture, Use Cases & API Specification

| Attribute | Value |
|---|---|
| Document type | Solution Architecture / High-Level Design |
| Version | 1.0 |
| API runtime | Rust |
| Web framework | Axum |
| Async runtime | Tokio |
| Architecture | Modular Monolith API + independent background workers |
| Database | Azure Cosmos DB for NoSQL |
| Messaging | Azure Service Bus |
| Background processing | Rust worker services |
| Authentication | OAuth 2.0 / RFC 7662 Token Introspection |
| Observability | OpenTelemetry |
| Default consumption | Pull API |
| Optional consumption | Asynchronous HTTPS callback |
| Hosting | Azure Container Apps / Azure Kubernetes Service |

---

# 1. Executive Summary

The Centralized Notification Service is a shared platform capability for creating, storing, retrieving and delivering in-app/application notifications across multiple applications and microservices.

It acts as the central system of record for application notifications.

The service provides two consumption mechanisms:

1. **Pull:** Authorized consumers retrieve notifications through REST APIs.
2. **Push:** Registered subscribers optionally receive notifications through asynchronous HTTPS callbacks.

Pull is the default consumption mechanism. Push is optional and must never be required for a notification to become available.

The service owns:

- Notification creation and persistence.
- Notification retrieval and expiration.
- Subscription registration and lifecycle management.
- Callback endpoint verification.
- Asynchronous callback delivery.
- Delivery attempts, retries and failure tracking.
- Dead-letter management and controlled replay.

The service does not send email, SMS or mobile push notifications through external messaging providers.

The calling application remains responsible for deciding whether email or SMS is required and sending it through its own provider integration.

### 1.1 Business objectives

- Centralize notification storage and retrieval.
- Provide a consistent notification API across applications.
- Support multi-tenant data isolation.
- Provide optional subscriber registration and callback delivery.
- Support durable, asynchronous processing.
- Handle transient failures through bounded retries.
- Retain delivery history and terminal failure information.
- Support opaque access tokens through standard OAuth 2.0 validation.
- Provide scalable background processing independently of API traffic.

### 1.2 Architectural principles

1. Persist notifications before reporting successful creation.
2. Pull availability must not depend on callback delivery.
3. Enforce tenant isolation across every operation.
4. Keep API and background processing independently scalable.
5. Use at-least-once delivery with idempotent processing.
6. Keep callback credentials protected.
7. Validate callback endpoints to prevent SSRF.
8. Use Cosmos DB Change Feed and Service Bus for reliable asynchronous processing.
9. Keep business logic independent of Cosmos DB and messaging implementations.
10. Use bounded retries, concurrency and tenant-level backpressure.

---

# 2. Scope

## 2.1 In scope

- Notification creation.
- Notification retrieval.
- Tenant and subject-scoped notification listing.
- Notification expiration.
- Subscription registration.
- Subscription verification.
- Subscription update, pause, resume and deletion.
- Asynchronous callback delivery.
- Delivery status tracking.
- Retry scheduling.
- Dead-letter handling.
- Controlled delivery replay.
- Idempotency.
- Tenant authorization.
- OpenTelemetry integration.

## 2.2 Out of scope

| Capability | Responsibility |
|---|---|
| User authentication | Central Identity Provider |
| Token issuance | Central Identity Provider |
| Initial API authentication | API Gateway or trusted resource-server validation |
| Business event ownership | Producing microservice |
| Email delivery | Calling application |
| SMS delivery | Calling application |
| Mobile push providers | Calling application or separate channel service |
| Subscriber callback implementation | Subscriber |
| User/device management | Identity or application-specific service |

The Notification Service does not become an identity provider or external messaging provider.

---

# 3. Core Domain Concepts

## 3.1 Tenant

A tenant represents the organizational boundary owning a notification or subscription.

All notification, subscription and delivery operations must be tenant-scoped.

The tenant identity must come from trusted authentication context or be validated against the authenticated caller's authorization.

## 3.2 Notification

A notification is a durable business message associated with a specific subject.

Each notification contains a stable envelope:

- notificationId
- tenantId
- subjectId
- origin
- source
- type
- subject
- schemaVersion
- correlationId
- eventTimestamp
- createdAt
- payload
- expiresAt

`source` identifies the authenticated producing service.

`origin` identifies the originating application or business system.

`subjectId` identifies the business entity or user for whom the notification is intended.

`subject` is the notification title or summary.

The payload is a type-specific JSON object. Its schema is versioned using `schemaVersion`.

Avoid adding business-specific properties to the common notification envelope. Put them inside `payload`.

## 3.3 Subscription

A subscription represents a registration by a subscribing application or service to receive notifications of a particular type for a particular subject.

Each subscription contains:

- subscriptionId
- tenantId
- subjectId
- type
- origin
- source
- callbackUrl
- callback credential reference
- status
- verification information
- version
- lifecycle timestamps

`source` identifies the authenticated subscribing application/service.

The service should enforce one active subscription per tenant, subject, subscribing source and notification type. Multiple callback endpoints require an explicitly supported multi-endpoint registration model.

## 3.4 Delivery

A delivery represents an attempt to deliver a particular notification to a particular subscription.

Each delivery contains:

- deliveryId
- tenantId
- subscriptionId
- notificationId
- subscriptionVersion
- state
- attemptCount
- nextRetryAt
- lastAttemptAt
- completedAt
- lastFailureCategory
- traceParent

Delivery state is maintained independently from notification availability.

## 3.5 Endpoint verification

Before a subscription becomes active, the subscriber must demonstrate control of the registered callback endpoint.

A one-time, short-lived challenge is sent to the endpoint.

The endpoint must return the expected challenge response or complete the documented authenticated verification process.

## 3.6 Opaque access token

Opaque access tokens are validated through the trusted OAuth 2.0 authorization server using RFC 7662 Token Introspection.

Never decode an opaque token as a JWT.

The Notification Service must not issue access tokens.

## 3.7 Channel responsibility

The Notification Service owns:

- In-app notification storage.
- Pull-based notification retrieval.
- Optional HTTPS callback delivery.

The calling application owns:

- Email delivery.
- SMS delivery.
- Mobile push delivery.
- External provider integration.
- Retries and delivery status for those external channels.

---

# 4. High-Level Architecture

The solution consists of two independently deployable components:

1. Notification API.
2. Notification Background Worker.

Both are implemented in Rust and can share common application and infrastructure libraries.

## 4.1 Technology stack

| Component | Technology | Responsibility |
|---|---|---|
| REST API | Rust + Axum | HTTP endpoints |
| Async runtime | Tokio | Asynchronous execution |
| Serialization | Serde | JSON serialization |
| Database | Azure Cosmos DB for NoSQL | Notifications, subscriptions and delivery records |
| Cosmos integration | Azure Cosmos Rust SDK | Database operations |
| Messaging | Azure Service Bus | Durable asynchronous work |
| Background workers | Rust + Tokio | Change Feed processing, delivery and retries |
| Authentication | OAuth 2.0 | Resource-server authentication |
| Token validation | RFC 7662 | Opaque token validation |
| Observability | OpenTelemetry | Traces, metrics and logs |
| Deployment | Azure Container Apps / AKS | API and worker hosting |

## 4.2 Logical architecture

```text
                 Calling Applications
                          |
                          |
                   API Gateway
                          |
                          |
                 Notification API
                    Rust + Axum
                          |
              Application State
                          |
             -----------------------
             |                     |
             v                     v
       Notification           Subscription
          Module                  Module
             |                     |
             -----------------------
                          |
                          v
                  Cosmos Repository
                          |
                          v
                  Azure Cosmos DB
                          |
                    Change Feed
                          |
                          v
                  Rust Background
                       Workers
                          |
                          v
                   Azure Service Bus
                          |
                          v
                  Delivery Workers
                          |
                          | HTTPS
                          v
                Subscriber Endpoints
```

Pull notification retrieval is independent of callback delivery.

## 4.3 API and worker separation

### Notification API

Responsibilities:

- Accept notification creation requests.
- Retrieve notifications.
- Manage subscriptions.
- Return delivery status.
- Validate authorization.
- Persist business records.

### Background Worker

Responsibilities:

- Process Cosmos DB Change Feed.
- Publish notification events to Service Bus.
- Resolve subscriptions.
- Create delivery records.
- Send callback requests.
- Schedule retries.
- Handle dead-lettered deliveries.
- Reconcile stuck work.
- Apply notification retention.

Workers must run independently from API instances and scale according to queue depth and processing latency.

---

# 5. Lifecycle Management

## 5.1 Notification lifecycle

| Status | Meaning |
|---|---|
| Available | Persisted and available for authorized retrieval |
| Expired | Passed retention policy |
| Deleted | Logically deleted according to policy |

Notification availability is not affected by callback delivery failures.

## 5.2 Subscription lifecycle

| Status | Meaning |
|---|---|
| PendingVerification | Registered but endpoint not verified |
| Active | Verified and eligible for delivery |
| Paused | Temporarily excluded from new delivery |
| Disabled | Explicitly disabled |
| VerificationExpired | Verification challenge expired |
| CredentialInvalid | Callback credential is invalid or expired |

Only active subscriptions receive new deliveries.

## 5.3 Delivery lifecycle

| Status | Meaning |
|---|---|
| Pending | Awaiting dispatch |
| InProgress | Worker has claimed the delivery |
| Succeeded | Callback accepted successfully |
| RetryScheduled | Transient failure; retry scheduled |
| DeadLettered | Retry budget exhausted or permanent failure |
| Cancelled | Cancelled by policy or operator |

## 5.4 Lifecycle rules

- Notification creation must commit before returning success.
- Subscription verification is mandatory before activation.
- Paused and disabled subscriptions do not receive new deliveries.
- Callback failures must not remove notifications from the pull store.
- Every delivery must have a stable identifier.
- State transitions must be protected against concurrent updates.
- Retry attempts must be bounded.

---

# 6. Functional Requirements

| ID | Requirement |
|---|---|
| FR-01 | Create notifications for an authorized tenant and subject |
| FR-02 | Retrieve a notification by ID |
| FR-03 | Retrieve notifications using filters and pagination |
| FR-04 | Expire notifications based on retention policy |
| FR-05 | Register callback subscriptions |
| FR-06 | Verify subscriber endpoints |
| FR-07 | Update, pause, resume and delete subscriptions |
| FR-08 | Match notifications with active subscriptions |
| FR-09 | Deliver notifications asynchronously |
| FR-10 | Track delivery status and attempts |
| FR-11 | Retry transient delivery failures |
| FR-12 | Dead-letter exhausted deliveries |
| FR-13 | Support controlled replay |
| FR-14 | Validate opaque access tokens |
| FR-15 | Maintain idempotency and audit records |

---

# 7. Non-Functional Requirements

## 7.1 Scalability

- API instances must be stateless.
- Workers must scale independently.
- All database operations must be asynchronous.
- Pagination and batch sizes must be bounded.
- Callback concurrency must be controlled.
- Tenant-level fairness must be maintained.
- Avoid unbounded in-memory processing.

## 7.2 Availability

Initial target: 99.9% monthly availability for control-plane APIs, subject to infrastructure configuration.

Pull notification retrieval must not depend on subscriber endpoint availability.

## 7.3 Reliability

- At-least-once processing.
- Deterministic delivery IDs.
- Conditional database writes.
- Idempotent message processing.
- Bounded retry policy.
- Database-backed delivery status.
- Broker dead-letter monitoring.
- Periodic reconciliation.

## 7.4 Security

- Tenant-level authorization.
- OAuth 2.0 token validation.
- TLS for all external communication.
- Secure callback credentials.
- SSRF protection.
- Secret redaction.
- Data retention and privacy policies.

---

# 8. API Specification

## 8.1 API conventions

Base URL:

```text
https://notification.example.com/v1
```

Conventions:

- JSON request and response bodies.
- camelCase property names.
- UTC ISO-8601 timestamps.
- Standard HTTP status codes.
- RFC 9457 Problem Details.
- `Idempotency-Key` for create operations.
- `ETag` and `If-Match` for concurrent subscription updates.
- Opaque continuation tokens for pagination.

All tenant and subject identifiers are validated against trusted identity and authorization context.

## 8.2 Notification APIs

### 8.2.1 Create notification

```http
POST /api/v1/{tenantId}/subjects/{subjectId}/notifications
Idempotency-Key: <unique-request-key>
Content-Type: application/json
```

Request:

```json
{
  "origin": "billing-portal",
  "type": "invoice.approved",
  "subject": "Invoice approved",
  "schemaVersion": 1,
  "correlationId": "CORRELATION-10001",
  "eventTimestamp": "2026-12-24T08:00:00Z",
  "payload": {
    "invoiceId": "INV-10001"
  },
  "expiresAt": "2027-01-24T08:00:00Z"
}
```

Rules:

- `tenantId` and `subjectId` come from the route.
- `source` is derived from trusted producer identity.
- `origin` is validated against producer policy.
- `type` is required.
- `subject` is required.
- `schemaVersion` is required.
- `eventTimestamp` is required.
- `payload` must be a valid JSON object.
- `expiresAt` is optional.
- Payload size and type-specific schema must be validated.

The notification is persisted before the API returns.

Response: `201 Created`

```json
{
  "notificationId": "NOTIFICATION-10001",
  "tenantId": "TENANT-0001",
  "subjectId": "USER-10001",
  "origin": "billing-portal",
  "source": "invoice-service",
  "type": "invoice.approved",
  "subject": "Invoice approved",
  "schemaVersion": 1,
  "correlationId": "CORRELATION-10001",
  "eventTimestamp": "2026-12-24T08:00:00Z",
  "payload": {
    "invoiceId": "INV-10001"
  },
  "status": "Available",
  "createdAt": "2026-12-24T08:00:01Z",
  "expiresAt": "2027-01-24T08:00:00Z",
  "deliveryResolutionStatus": "Pending"
}
```

The current endpoint implementation is a stub: it returns a representative
`201 Created` response and does not persist the notification.

`deliveryResolutionStatus` describes optional callback processing. It does not represent email or SMS delivery.

If the same idempotency key and payload are submitted again, return the original resource. Reusing the key with a different payload returns `409 Conflict`.

### 8.2.2 Get notification by ID

```http
GET /api/v1/{tenantId}/subjects/{subjectId}/notifications/{notificationId}
```

Response: `200 OK`

```json
{
  "notificationId": "NOTIFICATION-10001",
  "tenantId": "TENANT-0001",
  "subjectId": "USER-10001",
  "origin": "billing-portal",
  "source": "invoice-service",
  "type": "invoice.approved",
  "subject": "Invoice approved",
  "schemaVersion": 1,
  "correlationId": "CORRELATION-10001",
  "eventTimestamp": "2026-12-24T08:00:00Z",
  "payload": {
    "invoiceId": "INV-10001"
  },
  "status": "Available",
  "createdAt": "2026-12-24T08:00:01Z",
  "expiresAt": "2027-01-24T08:00:00Z"
}
```

Return `404` when the resource is absent or not visible to the caller.
The current stub returns representative data without looking up a notification.

### 8.2.3 List notifications

```http
GET /api/v1/{tenantId}/subjects/{subjectId}/notifications?type=invoice.approved&after=2026-12-01T00:00:00Z&limit=50
```

Supported filters:

| Parameter | Description |
|---|---|
| type | Notification type |
| source | Producing service |
| origin | Originating application |
| after | Event timestamp lower bound |
| before | Event timestamp upper bound |
| limit | Page size |
| pageToken | Continuation token |

Response: `200 OK`

```json
{
  "items": [
    {
      "notificationId": "NOTIFICATION-10001",
      "tenantId": "TENANT-0001",
      "subjectId": "USER-10001",
      "origin": "billing-portal",
      "source": "invoice-service",
      "type": "invoice.approved",
      "subject": "Invoice approved",
      "schemaVersion": 1,
      "correlationId": "CORRELATION-10001",
      "eventTimestamp": "2026-12-24T08:00:00Z",
      "payload": {
        "invoiceId": "INV-10001"
      },
      "createdAt": "2026-12-24T08:00:01Z",
      "expiresAt": "2027-01-24T08:00:00Z"
    }
  ],
  "nextPageToken": "opaque-continuation-token"
}
```

Requirements:

- Enforce a maximum page size.
- Use stable ordering.
- Use opaque continuation tokens.
- Avoid arbitrary cross-tenant searches.
- Consumers must tolerate concurrent writes and deduplicate by notification ID.

The current stub returns an empty page and does not query notification storage.

### 8.2.4 Read-state extension

Read acknowledgement is not included in the initial API.

If required later, introduce a separate consumer-specific read-state resource. Do not store a global read status on the notification because multiple consumers may have different read states.

## 8.3 Subscription APIs

### 8.3.1 Create subscription

```http
POST /api/v1/{tenantId}/subjects/{subjectId}/subscriptions
Idempotency-Key: <unique-request-key>
Content-Type: application/json
```

Request:

```json
{
  "origin": "billing-portal",
  "type": "invoice.approved",
  "callbackUrl": "https://consumer.example.com/hooks/notifications",
  "opaqueToken": "<opaque-bearer-token>"
}
```

The current endpoint implementation is a stub: it returns a representative
`202 Accepted` response and does not persist the subscription or perform
verification.

The `source` is derived from the authenticated subscribing service identity.

The callback credential must be accepted only over TLS and must never be returned in API responses.

Response: `202 Accepted`

```json
{
  "subscriptionId": "SUBSCRIPTION-10001",
  "tenantId": "TENANT-0001",
  "subjectId": "USER-10001",
  "origin": "billing-portal",
  "source": "consumer-service",
  "type": "invoice.approved",
  "callbackUrl": "https://consumer.example.com/hooks/notifications",
  "hasOpaqueToken": true,
  "status": "PendingVerification",
  "createdAt": "2026-12-24T08:00:00Z",
  "verification": {
    "expiresAt": "2026-12-24T08:10:00Z"
  }
}
```

### 8.3.2 Get subscription

```http
GET /api/v1/{tenantId}/subjects/{subjectId}/subscriptions/{subscriptionId}
```

Response: `200 OK`

Return the subscription metadata without exposing the opaque token.
The current stub returns representative metadata without looking up a subscription.

### 8.3.3 Update subscription

```http
PATCH /api/v1/{tenantId}/subjects/{subjectId}/subscriptions/{subscriptionId}
If-Match: "<etag>"
```

Request:

```json
{
  "callbackUrl": "https://consumer.example.com/hooks/v2/notifications",
  "opaqueToken": "<new-opaque-bearer-token>"
}
```

A callback URL or credential change must trigger the required verification process before the updated configuration becomes active.
The current stub returns representative updated metadata without persisting changes.

### 8.3.4 Pause subscription

```http
POST /api/v1/{tenantId}/subjects/{subjectId}/subscriptions/{subscriptionId}/pause
```

Response: `200 OK`

The current stub acknowledges the request without changing subscription state.

### 8.3.5 Resume subscription

```http
POST /api/v1/{tenantId}/subjects/{subjectId}/subscriptions/{subscriptionId}/resume
```

A subscription requiring verification must be verified before becoming active again.

Response: `200 OK`

The current stub acknowledges the request without changing subscription state.

### 8.3.6 Delete subscription

```http
DELETE /api/v1/{tenantId}/subjects/{subjectId}/subscriptions/{subscriptionId}
```

Response: `204 No Content`

Deletion must follow the configured retention and queued-delivery cancellation policy.
The current stub returns `204 No Content` without deleting a subscription.

### 8.3.7 Verify callback endpoint

The service sends a verification challenge to the registered endpoint.

```http
POST <callbackUrl>
Content-Type: application/json
Authorization: Bearer <subscription-opaque-token>
X-Notification-Verification: <one-time-challenge>
```

Request:

```json
{
  "type": "notification.endpoint_verification",
  "subscriptionId": "SUBSCRIPTION-10001",
  "challenge": "one-time-random-value",
  "expiresAt": "2026-12-24T08:10:00Z"
}
```

The subscriber must return the documented challenge response or complete the authenticated confirmation flow.

Challenge values must be:

- Cryptographically random.
- Single-use.
- Short-lived.
- Excluded from logs.
- Stored hashed where practical.

Only successful verification activates the subscription.

## 8.4 Delivery APIs

### 8.4.1 Get delivery status

```http
GET /api/v1/{tenantId}/subjects/{subjectId}/subscriptions/{subscriptionId}/deliveries/{deliveryId}
```

Response: `200 OK`

```json
{
  "deliveryId": "DELIVERY-10001",
  "tenantId": "TENANT-0001",
  "subscriptionId": "SUBSCRIPTION-10001",
  "notificationId": "NOTIFICATION-10001",
  "status": "RetryScheduled",
  "attemptCount": 1,
  "nextRetryAt": "2026-12-24T08:01:30Z",
  "lastFailureCategory": "HTTP_503",
  "createdAt": "2026-12-24T08:00:30Z",
  "updatedAt": "2026-12-24T08:00:30Z"
}
```

Only authorized operators or the owning subscriber may inspect delivery information.
The current stub returns representative delivery status without looking up a delivery.

### 8.4.2 Administrative delivery replay

```http
POST /internal/v1/{tenantId}/subjects/{subjectId}/subscriptions/{subscriptionId}/deliveries/{deliveryId}/replay
Idempotency-Key: <unique-request-key>
```

This is an internal operational endpoint, not a public subscriber API.

Record:

- Operator identity.
- Replay reason.
- Replay generation.
- Original delivery ID.
- Replay outcome.

Replay must be idempotent and subject to current authorization and callback security checks.

## 8.5 Callback delivery contract

Request:

```http
POST <validated-callback-url>
Content-Type: application/json
X-Notification-Delivery-Id: DELIVERY-10001
Authorization: Bearer <subscription-opaque-token>
```

Body:

```json
{
  "notificationId": "NOTIFICATION-10001",
  "tenantId": "TENANT-0001",
  "subjectId": "USER-10001",
  "origin": "billing-portal",
  "source": "invoice-service",
  "type": "invoice.approved",
  "subject": "Invoice approved",
  "schemaVersion": 1,
  "correlationId": "CORRELATION-10001",
  "eventTimestamp": "2026-12-24T08:00:00Z",
  "createdAt": "2026-12-24T08:00:01Z",
  "payload": {
    "invoiceId": "INV-10001"
  },
  "delivery": {
    "deliveryId": "DELIVERY-10001",
    "attempt": 1
  }
}
```

Default accepted responses:

- `200 OK`
- `201 Created`

`202 Accepted` may be supported through an explicit subscriber contract.

Redirect responses must not be treated as success, and redirects must not be followed automatically.

The caller's API access token must never be forwarded to subscribers.

---

# 9. API Error Handling

Use RFC 9457 Problem Details.

Example:

```json
{
  "type": "https://example.com/problems/subscription-not-verified",
  "title": "Subscription endpoint is not verified",
  "status": 409,
  "code": "SUBSCRIPTION_NOT_ACTIVE",
  "detail": "Verify the callback endpoint before activating this subscription.",
  "traceId": "00-abc123-def456-01"
}
```

| HTTP status | Scenario |
|---|---|
| 400 | Invalid request or unsupported filter |
| 401 | Missing or invalid access token |
| 403 | Tenant, scope or authorization failure |
| 404 | Resource absent or not visible |
| 409 | Idempotency conflict or invalid state |
| 410 | Expired notification or verification challenge |
| 413 | Payload too large |
| 422 | Invalid type, schema or configuration |
| 429 | Rate limit exceeded |
| 500 | Unexpected internal error |
| 503 | Temporary dependency failure |

Never report successful creation when persistence fails.

---

# 10. Cosmos DB Database Design

## 10.1 Database organization

Database name:

```text
Notifications
```

Use three primary containers:

| Container | Purpose |
|---|---|
| Subscriptions | Subscriber registration and configuration |
| Notifications | Durable notification records |
| SubscriptionDeliveries | Delivery attempts and outcomes |

Cosmos DB for NoSQL is the primary database.

The official Azure Cosmos DB Rust SDK will be used for database access.

## 10.2 Hierarchical partition keys

Our agreed partition key strategy:

### Subscriptions

```text
/tenantId
/source
/id
```

### Notifications

```text
/tenantId
/source
/id
```

### SubscriptionDeliveries

```text
/tenantId
/subscriptionId
/id
```

### Partitioning rationale

| Level | Purpose |
|---|---|
| tenantId | Tenant-level data isolation and routing |
| source | Producer or subscribing service grouping |
| subscriptionId | Subscription-specific delivery grouping |
| id | High-cardinality document distribution |

All partition-key properties must be present and non-null.

The `id` field is the document's unique GUID string.

### Query routing

For Subscriptions and Notifications:

| Query | Routing scope |
|---|---|
| tenantId | Tenant prefix |
| tenantId + source | Tenant/source prefix |
| tenantId + source + id | Complete hierarchical partition key |
| tenantId + subjectId | Tenant-scoped query across source values |
| tenantId + type | Tenant-scoped query across source values |

For SubscriptionDeliveries:

| Query | Routing scope |
|---|---|
| tenantId | Tenant prefix |
| tenantId + subscriptionId | Subscription prefix |
| tenantId + subscriptionId + id | Complete hierarchical partition key |

Queries should use the longest available hierarchical prefix.

**Important:** Because `/id` is the third partition-key level, individual document point reads require all three partition-key values. When the source is unknown, use an appropriately indexed tenant-scoped query rather than pretending the operation is a point read.

## 10.3 Indexing policies

Cosmos DB uses indexing policies rather than traditional SQL secondary indexes.

Configure policies explicitly for each container.

### Subscriptions indexes

| Field | Purpose |
|---|---|
| subjectId | Subject-specific subscription lookup |
| type | Notification type filtering |
| origin | Origin filtering |
| status | Active subscription filtering |
| createdAt | Subscription ordering |
| source | Service-specific filtering |

### Notifications indexes

| Field | Purpose |
|---|---|
| subjectId | Subject notification retrieval |
| source | Producer filtering |
| origin | Origin filtering |
| type | Event filtering |
| eventTimestamp | Date filtering |
| createdAt | Ordering |
| status | Lifecycle filtering |

### SubscriptionDeliveries indexes

| Field | Purpose |
|---|---|
| notificationId | Notification delivery lookup |
| state | Delivery state filtering |
| nextRetryAt | Retry scheduling |
| lastAttemptAt | Attempt monitoring |
| createdAt | History ordering |

Exclude `/payload/*` from indexing unless payload-level querying is explicitly required.

Add composite indexes for frequently used filter-and-sort combinations.

Example:

```json
{
  "compositeIndexes": [
    [
      {
        "path": "/subjectId",
        "order": "ascending"
      },
      {
        "path": "/eventTimestamp",
        "order": "descending"
      }
    ]
  ]
}
```

Do not create composite indexes for hypothetical query combinations. Add them based on measured query patterns.

## 10.4 Notification document

Container: `Notifications`

```json
{
  "id": "NOTIFICATION-10001",
  "tenantId": "TENANT-0001",
  "source": "invoice-service",

  "subjectId": "USER-10001",
  "origin": "billing-portal",
  "type": "invoice.approved",
  "subject": "Invoice approved",

  "schemaVersion": 1,
  "correlationId": "CORRELATION-10001",
  "eventTimestamp": "2026-12-24T08:00:00Z",

  "payload": {
    "invoiceId": "INV-10001"
  },

  "status": "Available",
  "createdAt": "2026-12-24T08:00:01Z",
  "expiresAt": "2027-01-24T08:00:00Z"
}
```

`source` is the authenticated producing service.

`subjectId` identifies the intended notification subject.

`payload` is a JSON object and its structure depends on notification type and schema version.

## 10.5 Subscription document

Container: `Subscriptions`

```json
{
  "id": "SUBSCRIPTION-10001",
  "tenantId": "TENANT-0001",
  "source": "consumer-service",

  "subjectId": "USER-10001",
  "origin": "billing-portal",
  "type": "invoice.approved",

  "callbackUrl": "https://consumer.example.com/hooks/notifications",
  "callbackCredentialRef": "CALLBACK-CREDENTIAL-10001",
  "hasOpaqueToken": true,

  "status": "Active",
  "version": 1,

  "verifiedAt": "2026-12-24T08:00:00Z",
  "createdAt": "2026-12-24T08:00:00Z",
  "updatedAt": "2026-12-24T08:00:00Z",
  "expiresAt": null
}
```

The callback bearer token must not be stored in plaintext.

Store the credential securely using envelope encryption and a managed key. Keep the credential reference in the subscription document.

Never expose the credential through ordinary subscription read operations, logs or Change Feed messages.

## 10.6 Subscription delivery document

Container: `SubscriptionDeliveries`

```json
{
  "id": "DELIVERY-10001",
  "tenantId": "TENANT-0001",
  "subscriptionId": "SUBSCRIPTION-10001",

  "notificationId": "NOTIFICATION-10001",
  "subscriptionVersion": 1,

  "state": "RetryScheduled",

  "attemptCount": 1,
  "maxAttempts": 3,

  "traceParent": "00-abc123-def456-01",

  "lastAttemptAt": "2026-12-24T08:00:30Z",
  "nextRetryAt": "2026-12-24T08:01:30Z",
  "completedAt": null,

  "lastHttpStatus": 503,
  "lastFailureCategory": "HTTP_503",

  "createdAt": "2026-12-24T08:00:05Z",
  "updatedAt": "2026-12-24T08:00:30Z"
}
```

Each notification-subscription combination must have its own delivery record.

Update the same delivery document for subsequent attempts. A separate attempt-history container can be introduced if detailed per-attempt auditing becomes necessary.

## 10.7 Idempotency

Use deterministic identifiers or dedicated idempotency records to prevent duplicate notification creation.

Idempotency records must include:

- Tenant ID.
- Idempotency key.
- Request fingerprint.
- Resource ID.
- Creation timestamp.
- Expiration timestamp.

A repeated request with the same key and payload returns the original result.

A repeated key with a different payload returns `409 Conflict`.

---

# 11. Cosmos DB Change Feed and Messaging

## 11.1 Change Feed strategy

Use Cosmos DB Change Feed to detect newly created notifications.

The Change Feed processor runs in the Rust background worker and publishes notification-created events to Azure Service Bus.

The processing flow:

```text
Notification API
      |
      v
Cosmos DB Notifications Container
      |
      v
Cosmos DB Change Feed
      |
      v
Rust Change Feed Worker
      |
      v
Azure Service Bus
      |
      v
Notification Delivery Worker
```

Use a dedicated Change Feed lease container.

The worker must be restartable and checkpoint its progress.

## 11.2 Outbox consistency decision

The agreed three-level partition key includes `/id`.

Because each document has its own final partition-key value, a notification and a separate outbox document cannot share the complete logical partition key.

Therefore, do not implement the original same-partition notification-plus-outbox transactional batch under this partitioning scheme.

Instead:

1. Persist the notification.
2. Detect its creation through Change Feed.
3. Publish a deterministic Service Bus message.
4. Checkpoint only after successful publication.
5. Make publication and consumers idempotent.

A crash between publishing and checkpointing can cause duplicate messages. This is expected and must be handled through idempotency.

The persisted notification remains available to pull consumers even if Service Bus is temporarily unavailable.

## 11.3 Service Bus topology

Use separate logical queues:

```text
Azure Service Bus
│
├── notification-commands
│   └── resolve-subscription
│
├── notification-deliveries
│   ├── push-dispatch
│   └── scheduled-retry
│
└── Dead-letter queues
    ├── notification-commands/$DeadLetterQueue
    └── notification-deliveries/$DeadLetterQueue
```

Queue messages should contain routing identifiers, not callback credentials or unnecessary notification payload copies.

Example:

```json
{
  "messageId": "RESOLVE-NOTIFICATION-10001",
  "type": "ResolveSubscription",
  "tenantId": "TENANT-0001",
  "subjectId": "USER-10001",
  "notificationId": "NOTIFICATION-10001",
  "notificationType": "invoice.approved",
  "traceparent": "00-abc123-def456-01"
}
```

Use deterministic message IDs and consumer-side deduplication.

## 11.4 Subscription resolution

The worker resolves matching subscriptions using:

- tenantId
- subjectId
- type

The subscription `source` identifies the subscriber application, while notification `source` identifies the producer. These fields must not be confused.

Do not enumerate every subscription in a tenant for each notification.

Use tenant-scoped queries, indexed filters and bounded result processing.

## 11.5 Delivery scheduling

Once an active subscription is found:

1. Create a deterministic delivery ID.
2. Persist the delivery document.
3. Publish a delivery command to Service Bus.
4. Dispatch the HTTPS callback.
5. Persist the result.
6. Schedule retries where appropriate.

A delivery ID can be derived from notification ID, subscription ID and replay generation.

---

# 12. Background Worker Responsibilities

Implement background processing as independent Rust worker processes using Tokio.

| Worker | Responsibility |
|---|---|
| Change Feed Publisher | Detect notification creation and publish Service Bus messages |
| Subscription Resolver | Find matching active subscriptions |
| Delivery Dispatcher | Execute callback requests |
| Retry Processor | Schedule and process retries |
| Verification Worker | Send and evaluate endpoint challenges |
| Reconciliation Worker | Repair stale or inconsistent processing state |
| Retention Worker | Expire eligible records |

Workers must:

- Support cancellation and graceful shutdown.
- Use bounded concurrency.
- Use asynchronous I/O.
- Persist progress.
- Be safe to restart.
- Handle duplicate messages.
- Avoid unbounded in-memory queues.

Do not use Azure Functions.

Deploy the API and workers as independent Rust services or containers.

Azure Container Apps is a suitable initial hosting option, with separate scaling rules for API and workers.

---

# 13. Retry and Dead-Letter Policy

Initial policy:

- Three total attempts.
- One initial attempt.
- Two retries.
- Exponential backoff with jitter.
- Configurable callback timeout.
- Bounded `Retry-After` handling.

Retry transient failures:

- Connection failures.
- Timeouts.
- HTTP 408.
- HTTP 429.
- Retryable HTTP 5xx.

Do not automatically retry:

- Successful accepted responses.
- Most permanent HTTP 4xx responses.
- Invalid callback destinations.
- Invalid or unsafe endpoint configurations.

On callback `401` or `403`, mark the subscription `CredentialInvalid` and stop retrying until credential rotation and required reverification.

After retry exhaustion:

1. Mark the delivery `DeadLettered`.
2. Persist safe failure information.
3. Maintain broker DLQ visibility.
4. Generate an operational alert.
5. Allow controlled replay.

The database delivery record is the operational source of truth.

---

# 14. Callback Security

All callback requests must pass SSRF protections.

Requirements:

- HTTPS only.
- Validate certificate and hostname.
- Reject loopback and private IP addresses by default.
- Reject link-local, multicast and cloud metadata addresses.
- Resolve and validate DNS.
- Protect against DNS rebinding.
- Do not follow redirects.
- Restrict ports.
- Limit request timeout.
- Limit response size.
- Revalidate destinations before every callback.
- Do not permit credentials or URL fragments in callback URLs.

Private callback destinations, if required, must use an explicit allowlisted private-network integration.

Callback credentials must be encrypted and must never appear in logs, traces, queue messages or normal API responses.

---

# 15. Authentication and Authorization

The service uses the existing centralized Identity Provider.

It does not issue access tokens.

For opaque tokens, use RFC 7662 Token Introspection.

The validation flow:

1. Caller sends an access token.
2. API Gateway or the trusted resource server validates the token.
3. The trusted issuer returns the introspection result.
4. The service validates active status, issuer, audience, expiry and scopes.
5. Tenant and subject authorization is enforced.
6. The verified identity context is used for processing.

If API Gateway performs validation, only accept identity headers over trusted gateway connectivity. Do not trust arbitrary caller-provided identity headers.

Fail closed when token validity cannot be established.

There are two separate credentials:

- Caller API access token: authenticates the request to the Notification Service.
- Subscription opaque token: authenticates callback delivery to the subscriber.

Never forward the caller's API token to a subscriber.

---

# 16. OpenTelemetry and Observability

Use OpenTelemetry with W3C Trace Context.

Propagate:

- traceparent
- tracestate

Across:

- Notification API.
- Cosmos DB operations.
- Change Feed processing.
- Service Bus.
- Subscription resolution.
- Callback dispatch.
- Retry processing.
- Token introspection.

Suggested instrumentation names:

```text
Platform.Notification.Api
Platform.Notification.Application
Platform.Notification.Infrastructure
Platform.Notification.Worker
Platform.Notification.Delivery
```

Initial metrics:

| Metric | Purpose |
|---|---|
| notification_api_request_duration | API latency |
| notification_created_total | Creation volume |
| notification_pull_total | Pull volume |
| notification_subscription_active | Active subscriptions |
| notification_delivery_attempts_total | Delivery attempts |
| notification_delivery_success_total | Successful deliveries |
| notification_delivery_failure_total | Failed deliveries |
| notification_queue_depth | Pending queue work |
| notification_oldest_message_age | Processing delay |
| notification_change_feed_lag | Change Feed delay |
| notification_dlq_messages | Dead-letter volume |
| notification_cosmos_ru_consumption | Database consumption |

Do not use tenant, subscription or notification IDs as metric dimensions because of cardinality.

Use structured logs with appropriate sensitive-data redaction.

---

# 17. Deployment Architecture

## 17.1 Hosting

**Notification API**

- Rust.
- Axum.
- Tokio.
- Stateless deployment.
- Horizontal scaling.

**Background Workers**

- Rust.
- Tokio.
- Independent deployment.
- Independent scaling.
- Graceful shutdown and restart support.

Azure Container Apps is the recommended initial hosting platform.

## 17.2 Azure infrastructure

```text
Azure Resource Group
│
├── Notification API
│   └── Rust + Axum Container
│
├── Notification Workers
│   ├── Change Feed Publisher
│   ├── Subscription Resolver
│   ├── Delivery Dispatcher
│   ├── Retry Processor
│   └── Reconciliation Worker
│
├── Azure Cosmos DB
│   ├── Notifications
│   ├── Subscriptions
│   ├── SubscriptionDeliveries
│   └── Change Feed Leases
│
├── Azure Service Bus
│   ├── Notification Commands
│   ├── Notification Deliveries
│   └── Dead-letter Queues
│
├── Azure Key Vault
│
├── API Gateway
│
├── Central Identity Provider
│
└── OpenTelemetry Backend
```

Use separate workload identities for API and worker processes.

Apply least-privilege permissions.

---

# 18. Performance and Capacity

Initial targets are testing objectives, not guarantees.

| Operation | P95 target | P99 target |
|---|---:|---:|
| Create notification | 300 ms | 750 ms |
| Get notification | 150 ms | 400 ms |
| List notifications | 300 ms | 750 ms |
| Create subscription | 400 ms | 900 ms |
| Get delivery status | 200 ms | 500 ms |

Processing targets:

| Operation | Initial target |
|---|---|
| Change Feed to Service Bus | P95 under 5 seconds |
| Start subscription resolution | P95 under 10 seconds |
| Normal callback dispatch | P95 under 30 seconds after queueing |

Capacity testing must cover:

- Tenant distribution.
- Source distribution.
- Subscription counts.
- Notification volume.
- Callback latency.
- Callback failures.
- Cosmos DB RU consumption.
- Physical partition distribution.
- Queue depth.
- Retry amplification.
- Worker concurrency.

Do not establish fixed RU/s, worker concurrency or queue partition counts without representative load testing.

---

# 19. Cost Optimization

1. Use tenant-scoped database queries.
2. Use explicit indexing policies.
3. Exclude large payload paths from indexing.
4. Keep queue messages small.
5. Use bounded asynchronous processing.
6. Configure retention and TTL.
7. Avoid unnecessary database reads.
8. Avoid unbounded callback retries.
9. Apply per-tenant and per-destination concurrency limits.
10. Monitor RU consumption, indexing overhead and messaging operations.

---

# 20. Implementation Phases

## Phase 1: Project foundation and pull notifications

- Rust project setup.
- Axum modular architecture.
- Application configuration.
- Shared application state.
- Cosmos DB client integration.
- Notification repository.
- Notification creation.
- Notification point retrieval and listing.
- Tenant authorization.
- Idempotency.
- OpenTelemetry.
- Basic integration tests.

## Phase 2: Subscription management

- Subscription repository.
- Subscription registration.
- Subscription retrieval.
- Subscription updates.
- Pause, resume and deletion.
- Endpoint verification.
- Secure callback credential storage.
- Subscription indexing and versioning.

## Phase 3: Background processing and push

- Rust worker application.
- Cosmos DB Change Feed.
- Service Bus integration.
- Subscription resolution.
- Delivery record creation.
- Callback dispatcher.
- Retry scheduling.
- Dead-letter handling.
- Delivery status APIs.

## Phase 4: Production hardening

- Reconciliation.
- Controlled replay.
- Tenant-level backpressure.
- Rate limiting.
- High-volume load testing.
- SSRF security testing.
- Token introspection failure testing.
- Disaster recovery.
- Retention and privacy validation.

---

# 21. Final Architectural Decisions

| Area | Final decision |
|---|---|
| Programming language | Rust |
| API framework | Axum |
| Async runtime | Tokio |
| Application architecture | Modular Monolith |
| API entry point | `main.rs` |
| Application composition | `app.rs` |
| Library entry point | `lib.rs` |
| Initial modules | Health, Notification |
| Database | Azure Cosmos DB for NoSQL |
| Subscriptions partition key | `/tenantId` → `/source` → `/id` |
| Notifications partition key | `/tenantId` → `/source` → `/id` |
| Deliveries partition key | `/tenantId` → `/subscriptionId` → `/id` |
| Secondary indexing | Cosmos DB indexing policies |
| Database client | Shared CosmosClient |
| Database abstraction | Module-owned repository traits |
| Messaging | Azure Service Bus |
| Change Feed | Rust background worker |
| Background processing | Independent Rust + Tokio workers |
| Hosting | Azure Container Apps / AKS |
| Authentication | Existing Identity Provider |
| Token validation | OAuth 2.0 RFC 7662 |
| Observability | OpenTelemetry |
| Delivery guarantee | At least once |
| Default consumption | Pull |
| Optional consumption | HTTPS callback |
| Email/SMS | Caller-owned responsibility |

---

# 22. Important Design Considerations

The following points must be validated during implementation:

1. The `/id` third hierarchical partition level requires the complete partition key for point reads.
2. Tenant/source prefix queries must use the appropriate indexed query patterns.
3. The agreed partition hierarchy does not permit a separate notification and outbox document to participate in the same logical-partition transaction. Use Change Feed publishing instead.
4. Change Feed publication and Service Bus consumption must be idempotent.
5. Cosmos DB indexing policies must be tested against actual query plans and RU consumption.
6. A high-volume tenant or source must be evaluated for partition distribution and throughput.
7. Delivery and notification retention must follow business and audit requirements.
8. Service Bus Rust client capabilities must be validated for message locks, scheduled delivery, settlement, retries and dead-letter operations before selecting the implementation library.
9. Callback credentials must be protected independently from notification payloads.
10. The API must never expose cross-tenant data, even when a resource identifier is known.

**Final design principle:** The Notification Service is a centralized, multi-tenant notification platform built with Rust and Axum, Cosmos DB for durable document storage, and independently scalable Tokio workers for asynchronous delivery. Business functionality remains independent of infrastructure implementations, and pull-based notification availability is never coupled to callback delivery success.