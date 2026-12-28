use std::fmt::{Display, Formatter, Result};
use uuid::Uuid;
#[derive(Debug, PartialEq, Clone)]
pub struct ContractId(Uuid);

impl ContractId {
    pub fn generate(ts: jiff::Timestamp) -> Self {
        let ts = uuid::Timestamp::from_unix(
            uuid::NoContext,
            ts.as_second() as u64,
            ts.subsec_nanosecond() as u32,
        );
        Self(Uuid::new_v7(ts))
    }
}

impl Display for ContractId {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(f, "{}", self.0)
    }
}
