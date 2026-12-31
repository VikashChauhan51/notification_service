pub mod ErrorCodes {
    pub const REQUIRED: &str = "required";
    pub const INVALID: &str = "invalid";
    pub const NOT_FOUND: &str = "not_found";
    pub const DUPLICATE: &str = "duplicate";
    pub const TOO_LARGE: &str = "too_large";
    pub const TOO_SMALL: &str = "too_small";
    pub const OUT_OF_RANGE: &str = "out_of_range";
    pub const CONSTRAINT_VIOLATION: &str = "constraint_violation";
    pub const INVALID_PARTITION_KEY: &str = "invalid_partition_key";
    pub const SERIALIZATION_FAILED: &str = "serialization_failed";
    pub const DESERIALIZATION_FAILED: &str = "deserialization_failed";
    pub const CONNECTION_FAILED: &str = "connection_failed";
    pub const TIMEOUT: &str = "timeout";
    pub const QUERY_FAILED: &str = "query_failed";
}