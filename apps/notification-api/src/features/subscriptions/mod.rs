pub mod create;
pub mod delete;
pub mod get_by_id;
pub mod list;
pub mod routes;
pub mod update_status;

use uuid::Uuid;

use crate::common::errors::CommonHttpError;

fn parse_uuid(value: &str, field: &'static str) -> Result<Uuid, CommonHttpError> {
    Uuid::parse_str(value).map_err(|_| CommonHttpError::invalid_uuid(field))
}
