use std::{fmt, str::FromStr};

use crate::error::domain::DomainError;

#[derive(Debug, Default, PartialEq, Clone, Eq, Hash)]
pub struct Immatriculation(String);

impl Immatriculation {
    pub fn new(immat: String) -> Result<Self, DomainError> {
        //TODO validateurs
        Ok(Self(immat))
    }
}

impl fmt::Display for Immatriculation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}
