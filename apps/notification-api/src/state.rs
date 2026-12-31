use std::sync::Arc;

use notification_infrastructure::SubscriptionRepository;

use crate::{crypto::TokenCipher, metrics::ApiMetrics};

#[derive(Clone)]
pub struct AppState {
    pub(crate) repository: Arc<dyn SubscriptionRepository>,
    pub(crate) token_cipher: TokenCipher,
    pub(crate) metrics: ApiMetrics,
}

impl AppState {
    pub fn new(repository: Arc<dyn SubscriptionRepository>, token_cipher: TokenCipher) -> Self {
        Self {
            repository,
            token_cipher,
            metrics: ApiMetrics::new(),
        }
    }
}
