use std::fmt::{Display, Formatter, Result};
use uuid::Uuid;

#[derive(Debug, PartialEq, Clone)]
pub struct ClientId(pub Uuid);

impl Display for ClientId {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(f, "{}", self.0)
    }
}
