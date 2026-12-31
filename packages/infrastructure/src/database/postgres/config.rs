use std::env::{self, VarError};

use thiserror::Error;

#[derive(Debug, Error)]
pub(crate) enum PostgresConfigurationError {
    #[error("required environment variable {0} is missing")]
    MissingVariable(&'static str),
    #[error("environment variable {0} is not valid Unicode")]
    InvalidUnicode(&'static str),
    #[error("environment variable DATABASE_MAX_CONNECTIONS must be a positive integer")]
    InvalidMaxConnections,
}

/// Connection and token-encryption settings for PostgreSQL.
pub(crate) struct PostgresConfig {
    database_url: String,
    max_connections: u32,
}

impl PostgresConfig {
    fn new(database_url: impl Into<String>) -> Self {
        Self {
            database_url: database_url.into(),
            max_connections: 10,
        }
    }

    pub(crate) fn from_env() -> Result<Self, PostgresConfigurationError> {
        let mut config = Self::new(required_variable("DATABASE_URL")?);

        match env::var("DATABASE_MAX_CONNECTIONS") {
            Ok(value) => {
                config.max_connections = value
                    .parse::<u32>()
                    .ok()
                    .filter(|value| *value > 0)
                    .ok_or(PostgresConfigurationError::InvalidMaxConnections)?;
            }
            Err(VarError::NotPresent) => {}
            Err(VarError::NotUnicode(_)) => {
                return Err(PostgresConfigurationError::InvalidUnicode(
                    "DATABASE_MAX_CONNECTIONS",
                ));
            }
        }

        Ok(config)
    }

    pub(crate) fn database_url(&self) -> &str {
        &self.database_url
    }

    pub(crate) fn max_connections(&self) -> u32 {
        self.max_connections
    }
}

fn required_variable(name: &'static str) -> Result<String, PostgresConfigurationError> {
    match env::var(name) {
        Ok(value) => Ok(value),
        Err(VarError::NotPresent) => Err(PostgresConfigurationError::MissingVariable(name)),
        Err(VarError::NotUnicode(_)) => Err(PostgresConfigurationError::InvalidUnicode(name)),
    }
}
