pub mod client_service;
pub mod vehicule_service;
use crate::model::contract_status::ContractStatus;
const STATUTS_CONTRAT_ACTIFS: &[ContractStatus] = &[
    ContractStatus::EnCours,
    ContractStatus::EnRetard,
    ContractStatus::EnAttente,
];
