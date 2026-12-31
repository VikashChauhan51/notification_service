
/// Database error codes.
pub mod database {
    pub const REQUIRED: &str = "database_required";
    pub const DUPLICATE: &str = "database_duplicate";
    pub const NOT_FOUND: &str = "database_not_found";
    pub const CONSTRAINT_VIOLATION: &str = "database_constraint_violation";
    pub const INVALID_PARTITION_KEY: &str = "database_invalid_partition_key";
    pub const SERIALIZATION_FAILED: &str = "database_serialization_failed";
    pub const DESERIALIZATION_FAILED: &str = "database_deserialization_failed";
    pub const CONNECTION_FAILED: &str = "database_connection_failed";
    pub const TIMEOUT: &str = "database_timeout";
    pub const QUERY_FAILED: &str = "database_query_failed";
}