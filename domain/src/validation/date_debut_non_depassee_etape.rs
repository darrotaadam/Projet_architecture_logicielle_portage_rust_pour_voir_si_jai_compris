use crate::{
    error::domain::DomainError,
    validation::{demande_reservation::DemandeReservation, etape_validation::EtapeValidation},
};

#[derive()]
pub struct DateDebutNonPasseeEtape {}

impl EtapeValidation<DemandeReservation> for DateDebutNonPasseeEtape {
    fn verifier(&self, a_valider: &DemandeReservation) -> Result<(), DomainError> {
        if a_valider.contrat().get_date_debut() < a_valider.aujourdhui() {
            return Err(DomainError::IllegalArgumentError(
                "La date de début du contrat ne peut pas être antérieure à aujourd'hui".to_string(),
            ));
        }
        Ok(())
    }
}
