use std::fmt::{Display, Formatter, Result};

#[derive(Debug, PartialEq, Clone)]
pub struct NumPermis(pub String);

impl Display for NumPermis {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(f, "{}", self.0)
    }
}
