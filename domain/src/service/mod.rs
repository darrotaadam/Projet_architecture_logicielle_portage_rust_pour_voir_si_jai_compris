pub mod client_service;
pub mod vehicule_service;
use crate::model::new_type::contract_status::StatutContrat;
const STATUTS_CONTRAT_ACTIFS: &[StatutContrat] = &[
    StatutContrat::EnCours,
    StatutContrat::EnRetard,
    StatutContrat::EnAttente,
];

const DELAI_TOLERE_AVANT_ANNULATION_JOURS: usize = 0;
pub mod contrat_service;
