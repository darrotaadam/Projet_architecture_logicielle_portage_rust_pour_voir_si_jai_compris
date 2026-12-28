use std::sync::Arc;

use crate::validation::{
    demande_reservation::DemandeReservation, etape_validation::EtapeValidation,
    vehicule_validator::VehiculeValidator,
};

pub struct VehiculeLouableEtape {
    validator: Arc<VehiculeValidator>,
}

impl VehiculeLouableEtape {
    pub fn new(validator: Arc<VehiculeValidator>) -> Self {
        Self { validator }
    }
}

impl<'a> EtapeValidation<DemandeReservation<'a>> for VehiculeLouableEtape {
    fn verifier(
        &self,
        demande: &DemandeReservation,
    ) -> Result<(), crate::error::domain::DomainError> {
        self.validator.valider_louable(demande.vehicule())
    }
}
