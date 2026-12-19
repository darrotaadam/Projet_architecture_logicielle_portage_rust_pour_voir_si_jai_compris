#[derive(Debug, PartialEq)]
pub enum ContractStatus {
    EnAttente,
    EnCours,
    Termine,
    EnRetard,
    Annule,
}
