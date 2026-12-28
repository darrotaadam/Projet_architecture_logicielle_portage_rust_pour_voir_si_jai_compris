use std::fmt::{Display, Formatter, Result};

#[derive(Debug, Default, PartialEq, Clone, Eq, Hash)]
pub struct Immatriculation(pub String);
//TODO : definir constructeur et validateur pour immatriculation

impl Display for Immatriculation {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(f, "{}", self.0)
    }
}
