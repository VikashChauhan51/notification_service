pub mod codes;

use serde::{Deserialize, Serialize};

/// Represents a single validation error.
///
/// Each validation error identifies the field that failed validation,
/// provides an error code, and includes a human-readable description.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
pub struct ValidationError {
    /// Machine-readable error code identifying the validation failure.
    ///
    /// Examples: `required`, `invalid`, `too_large`, `out_of_range`.
    pub code: String,

    /// Name of the field associated with the validation error.
    ///
    /// Field names should follow the API's property naming convention,
    /// such as `tenantId` or `callbackUrl`.
    pub field: String,

    /// Human-readable description of the validation failure.
    pub message: String,
}

/// Represents a collection of validation errors.
///
/// This type groups all validation failures detected during an operation,
/// allowing multiple errors to be returned together instead of stopping
/// validation at the first failure.
///
/// # Examples
///
/// ```rust
/// use notification_domain::errors::{ValidationError, ValidationErrors};
///
/// let errors = ValidationErrors {
///     errors: vec![
///         ValidationError {
///             code: "required".to_string(),
///             field: "origin".to_string(),
///             message: "Origin is required.".to_string(),
///         },
///     ],
/// };
/// ```
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
pub struct ValidationErrors {
    /// Collection of individual validation errors.
    pub errors: Vec<ValidationError>,
}
