#[derive(Debug, PartialEq)]
pub enum ContractStatus {
    EnAttente,
    EnCours,
    Termine,
    EnRetard,
    Annule,
}

impl Default for ContractStatus {
    fn default() -> Self {
        Self::EnAttente
    }
}
