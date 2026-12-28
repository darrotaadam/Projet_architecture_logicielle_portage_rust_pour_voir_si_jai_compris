use jiff::Span;

use crate::{
    error::domain::DomainError,
    validation::{demande_reservation::DemandeReservation, etape_validation::EtapeValidation},
};

const AGE_MAJORITE: i16 = 18;

pub struct ClientMajeurEtape {}

impl EtapeValidation<DemandeReservation> for ClientMajeurEtape {
    fn verifier(&self, a_valider: &DemandeReservation) -> Result<(), DomainError> {
        let age: i16 = (a_valider.aujourdhui().clone()
            - a_valider.client().get_date_naissance().clone())
        .get_years();
        if age < AGE_MAJORITE {
            return Err(DomainError::ClientMineurError(
                a_valider.client().get_id().clone(),
            ));
        }
        Ok(())
    }
}
