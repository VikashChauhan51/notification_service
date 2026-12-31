use std::error::Error;

use thiserror::Error;

#[derive(Debug, Error)]
#[error("database operation failed")]
pub struct DatabaseError {
    #[source]
    source: Box<dyn Error + Send + Sync>,
}

impl DatabaseError {
    pub fn new(source: impl Error + Send + Sync + 'static) -> Self {
        Self {
            source: Box::new(source),
        }
    }
}
