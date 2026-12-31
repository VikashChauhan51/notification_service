use std::error::Error;

use thiserror::Error;

#[derive(Debug, Error)]
#[error("database operation failed")]
pub struct DatabaseError {
    #[source]
    source: Box<dyn Error + Send + Sync>,
}

#[derive(Debug, Error)]
#[error("database initialization failed")]
pub struct DatabaseInitializationError {
    #[source]
    source: Box<dyn Error + Send + Sync>,
}

impl DatabaseInitializationError {
    pub(crate) fn new(source: impl Error + Send + Sync + 'static) -> Self {
        Self {
            source: Box::new(source),
        }
    }
}

impl DatabaseError {
    pub fn new(source: impl Error + Send + Sync + 'static) -> Self {
        Self {
            source: Box::new(source),
        }
    }
}
