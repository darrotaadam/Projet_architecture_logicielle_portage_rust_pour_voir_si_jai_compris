pub mod client_service;
pub mod vehicule_service;

const STATUTS_CONTRAT_ACTIFS: &[ContractStatus] = &[
    ContractStatus::EnCours,
    ContractStatus::EnRetard,
    ContractStatus::EnAttente,
];
