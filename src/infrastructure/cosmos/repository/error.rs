use std::{
    error::Error,
    fmt::{Display, Formatter},
};

#[derive(Debug)]
pub enum RepositoryError {
    InvalidDocument(&'static str),
    NotFound,
    Conflict,
    Throttled,
    Storage(Box<dyn Error + Send + Sync>),
}

impl Display for RepositoryError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidDocument(detail) => formatter.write_str(detail),
            Self::NotFound => formatter.write_str("the document was not found"),
            Self::Conflict => formatter.write_str("the document conflicts with existing data"),
            Self::Throttled => formatter.write_str("the database request was throttled"),
            Self::Storage(_) => formatter.write_str("the database operation failed"),
        }
    }
}

impl Error for RepositoryError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Storage(source) => Some(source.as_ref()),
            Self::InvalidDocument(_) | Self::NotFound | Self::Conflict | Self::Throttled => None,
        }
    }
}
