use std::fmt;
use uuid::Uuid;

use crate::error::domain::DomainError;
#[derive(Debug, PartialEq, Clone)]
pub struct ContractId(Uuid);

impl ContractId {
    pub fn new(val: &str) -> Result<Self, DomainError> {
        Uuid::parse_str(val)
            .map(|uuid| Self(uuid))
            .map_err(|err| DomainError::ConversionError(Box::new(err)))
    }
    pub fn generate(ts: jiff::Timestamp) -> Self {
        let ts = uuid::Timestamp::from_unix(
            uuid::NoContext,
            ts.as_second() as u64,
            ts.subsec_nanosecond() as u32,
        );
        Self(Uuid::new_v7(ts))
    }
}

impl fmt::Display for ContractId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}
