use crate::{
    error::domain::DomainError,
    validation::{demande_reservation::DemandeReservation, etape_validation::EtapeValidation},
};

#[derive()]
pub struct DateDebutNonPasseeEtape {}

impl<'a> EtapeValidation<DemandeReservation<'a>> for DateDebutNonPasseeEtape {
    fn verifier(&self, demande: &DemandeReservation) -> Result<(), DomainError> {
        if demande.contrat().get_date_debut() < demande.aujourdhui() {
            return Err(DomainError::IllegalArgumentError(
                "La date de début du contrat ne peut pas être antérieure à aujourd'hui".to_string(),
            ));
        }
        Ok(())
    }
}
