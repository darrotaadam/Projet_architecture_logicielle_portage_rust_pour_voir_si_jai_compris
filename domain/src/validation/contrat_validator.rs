use crate::model::contract::Contract;
use crate::validation::absence_chevauchement_etape::AbsenceChevauchementEtape;
use crate::validation::{
    chaine_validation::ChaineValidation, client_majeur_etape::ClientMajeurEtape,
    date_debut_non_depassee_etape::DateDebutNonPasseeEtape,
    demande_reservation::DemandeReservation, etape_validation::EtapeValidation,
    vehicule_louable_etape::VehiculeLouableEtape, vehicule_validator::VehiculeValidator,
};
use std::sync::Arc;
pub struct ContratValidator {
    chaine_reservation: ChaineValidation<DemandeReservation>,
}

impl ContratValidator {
    pub fn new(vehicule_validator: Arc<VehiculeValidator>) -> Self {
        let mut chaine_validation = ChaineValidation::new()
            .puis(DateDebutNonPasseeEtape {})
            .puis(ClientMajeurEtape {})
            .puis(VehiculeLouableEtape::new(vehicule_validator))
            .puis(AbsenceChevauchementEtape {});
        Self {
            chaine_reservation: chaine_validation,
        }
    }
}

pub fn est_meme_enregistrement(contrat: &Contract, existant: &Contract) -> bool {
    *contrat == *existant || *contrat.get_id() == *existant.get_id()
}
