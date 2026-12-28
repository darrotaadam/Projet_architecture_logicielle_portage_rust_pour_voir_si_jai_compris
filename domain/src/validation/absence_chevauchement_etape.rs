use crate::{
    error::domain::DomainError, model::contract::Contract, validation::{demande_reservation::DemandeReservation, etape_validation::EtapeValidation},
};

pub struct AbsenceChevauchementEtape {}

impl EtapeValidation<DemandeReservation> for AbsenceChevauchementEtape {
    fn verifier(&self, demande: &DemandeReservation) -> Result<(), DomainError> {
        let contrat:&Contract = demande.contrat();
        if !
    }
}
