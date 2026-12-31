use std::fmt::Display;
use strum_macros::{Display, EnumString};

#[derive(Debug, PartialEq, Clone, EnumString)]
pub enum StatutContrat {
    EnAttente,
    EnCours,
    Termine,
    EnRetard,
    Annule,
}

impl Default for StatutContrat {
    fn default() -> Self {
        Self::EnAttente
    }
}

impl Display for StatutContrat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}
