use jiff::{Span, Unit};

use crate::{
    error::domain::DomainError,
    validation::{demande_reservation::DemandeReservation, etape_validation::EtapeValidation},
};

const AGE_MAJORITE: i16 = 18;

pub struct ClientMajeurEtape {}

impl<'a> EtapeValidation<DemandeReservation<'a>> for ClientMajeurEtape {
    fn verifier(&self, demande: &DemandeReservation) -> Result<(), DomainError> {
        let age = demande
            .aujourdhui()
            .since((Unit::Year, *demande.client().get_date_naissance()))
            .map_err(|e| DomainError::TimeError(Box::new(e)))?
            .get_years();

        if age < AGE_MAJORITE {
            return Err(DomainError::ClientMineurError(
                demande.client().get_id().clone(),
            ));
        }
        Ok(())
    }
}
