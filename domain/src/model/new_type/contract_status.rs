#[derive(Debug, PartialEq)]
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
