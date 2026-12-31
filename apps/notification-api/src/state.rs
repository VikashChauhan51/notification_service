use std::sync::Arc;

use notification_infrastructure::{HealthRepository, SubscriptionRepository};

use crate::{crypto::TokenCipher, metrics::ApiMetrics};

#[derive(Clone)]
pub struct AppState {
    pub(crate) repository: Arc<dyn SubscriptionRepository>,
    pub(crate) health_repository: Arc<dyn HealthRepository>,
    pub(crate) token_cipher: TokenCipher,
    pub(crate) metrics: ApiMetrics,
}

impl AppState {
    pub fn new(
        repository: Arc<dyn SubscriptionRepository>,
        health_repository: Arc<dyn HealthRepository>,
        token_cipher: TokenCipher,
    ) -> Self {
        Self {
            repository,
            health_repository,
            token_cipher,
            metrics: ApiMetrics::new(),
        }
    }
}
