/// A trait for validating entities and other domain objects.
///
/// Implementors of this trait must provide a [`validate`](Validate::validate)
/// method that checks whether the object's fields satisfy the required
/// validation rules.
///
/// The method returns:
/// - `Ok(())` when the object is valid.
/// - `Err(ValidationErrors)` when one or more validation errors are found.
///
/// Implementations should collect all validation errors rather than returning
/// immediately after encountering the first error. This allows callers to
/// receive all validation failures in a single response.
///
/// # Examples
///
/// ```rust
/// use notification_domain::errors::{ValidationError, ValidationErrors};
/// use notification_domain::validation::Validate;
///
/// struct MyEntity {
///     field1: String,
///     field2: i32,
/// }
///
/// impl Validate for MyEntity {
///     fn validate(&self) -> Result<(), ValidationErrors> {
///         let mut errors = Vec::new();
///
///         if self.field1.trim().is_empty() {
///             errors.push(ValidationError {
///                 code: "required".to_string(),
///                 field: "field1".to_string(),
///                 message: "Field1 is required.".to_string(),
///             });
///         }
///
///         if self.field2 < 0 {
///             errors.push(ValidationError {
///                 code: "invalid_value".to_string(),
///                 field: "field2".to_string(),
///                 message: "Field2 must not be negative.".to_string(),
///             });
///         }
///
///         if errors.is_empty() {
///             Ok(())
///         } else {
///             Err(ValidationErrors { errors })
///         }
///     }
/// }
/// ```
///
/// # Design considerations
///
/// - Validation should be deterministic and free of side effects.
/// - Implementations should validate the object's own invariants.
/// - Error field names should consistently identify the corresponding fields.
/// - Sensitive values must never be included in validation error messages.
pub trait Validate {
    /// Validates the object against its defined validation rules.
    ///
    /// Returns `Ok(())` if all validation rules pass, or
    /// `Err(ValidationErrors)` containing all detected validation errors.
    ///
    /// # Errors
    ///
    /// Returns [`crate::errors::ValidationErrors`] when one or more
    /// validation rules are violated.
    fn validate(&self) -> Result<(), crate::errors::ValidationErrors>;
}
