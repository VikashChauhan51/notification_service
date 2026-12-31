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

#TODO