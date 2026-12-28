use std::fmt::{Display, Formatter, Result};
use uuid::Uuid;
#[derive(Debug, PartialEq, Clone)]
pub struct ContractId(Uuid);

impl Display for ContractId {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(f, "{}", self.0)
    }
}
