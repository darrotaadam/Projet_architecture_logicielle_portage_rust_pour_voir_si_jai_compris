use std::error::Error;
use std::fmt::{Display, Formatter, Result};
#[derive(Debug)]
pub struct IllegalArgumentError(pub String);

impl Display for IllegalArgumentError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(f, "[Argument invalide] : {:?}", self.0)
    }
}

impl Error for IllegalArgumentError {}
