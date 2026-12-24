use std::error::Error;

use azure_core::http::StatusCode;
use azure_data_cosmos::CosmosError;

use crate::modules::notifications::repository::RepositoryError;

pub(super) fn map_cosmos_error(error: CosmosError) -> RepositoryError {
    match error.status().status_code() {
        StatusCode::NotFound => RepositoryError::NotFound,
        StatusCode::Conflict | StatusCode::PreconditionFailed => RepositoryError::Conflict,
        StatusCode::TooManyRequests => RepositoryError::Throttled,
        _ => RepositoryError::Storage(Box::new(error) as Box<dyn Error + Send + Sync>),
    }
}

pub(super) fn storage_error(error: CosmosError) -> RepositoryError {
    RepositoryError::Storage(Box::new(error))
}
