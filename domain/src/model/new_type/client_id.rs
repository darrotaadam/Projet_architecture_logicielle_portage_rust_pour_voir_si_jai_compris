use std::fmt;
use uuid::Uuid;

use crate::error::domain::DomainError;

#[derive(Debug, PartialEq, Clone)]
pub struct ClientId(pub Uuid);

impl ClientId {
    pub fn new(val: &str) -> Result<Self, DomainError> {
        Uuid::parse_str(val)
            .map(|uuid| Self(uuid))
            .map_err(|err| DomainError::ConversionError(Box::new(err)))
    }
}

impl fmt::Display for ClientId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}
