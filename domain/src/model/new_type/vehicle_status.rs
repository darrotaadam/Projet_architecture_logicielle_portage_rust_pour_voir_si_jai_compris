use crate::error::domain::DomainError;
use std::{fmt::Display, str::FromStr};
use strum_macros::{Display, EnumString};

#[derive(Debug, PartialEq, Clone, EnumString)]
pub enum StatutVehicule {
    Disponible,
    EnLocation,
    EnPanne,
}

impl Display for StatutVehicule {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}
