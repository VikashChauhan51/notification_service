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

Configure `DATABASE_URL` before connecting. `DATABASE_MAX_CONNECTIONS` is optional and defaults to 10. Token encryption and decryption belong to the API layer: it must encrypt callback tokens before passing subscriptions to the repository and decrypt them after reads. Infrastructure stores the supplied ciphertext bytes without managing encryption keys.
