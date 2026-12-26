#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RequestValidationError {
    pub error_code: String,
    pub field: String,
    pub message: String,
}

impl RequestValidationError {
    pub fn new(
        error_code: impl Into<String>,
        field: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            error_code: error_code.into(),
            field: field.into(),
            message: message.into(),
        }
    }
}
