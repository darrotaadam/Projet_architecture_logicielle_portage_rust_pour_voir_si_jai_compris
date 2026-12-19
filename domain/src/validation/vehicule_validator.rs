use std::fs::exists;

use crate::{
    error::domain::DomainError,
    model::{new_type::immatriculation::Immatriculation, vehicule::Vehicule},
};

pub struct VehiculeValidator();

impl VehiculeValidator {
    pub fn valider_unicite_immatriculation(
        vehicule: &Vehicule,
        vehicule_existant: Option<&Vehicule>,
    ) -> Result<(), DomainError> {
        if vehicule_existant
            .filter(|existant| {
                vehicule != *existant
                    && vehicule.get_immatriculation() == existant.get_immatriculation()
            })
            .is_some()
        {
            Err(DomainError::VehiculeDejaExistantError(format!(
                "Un véhicule avec l'immatriculation {} existe déjà",
                vehicule_existant
                    .and_then(|v| Some(v.get_immatriculation()))
                    .unwrap_or(&Immatriculation("None".to_string()))
            )))
        } else {
            Ok(())
        }
    }

    pub fn valider_louable(vehicule: Vehicule) -> Result<(), DomainError> {
        if !vehicule.peut_etre_loue() {
            Err(DomainError::VehiculeEnPanneError(format!(
                "Impossible de réserver le véhicule {} en panne",
                vehicule.get_immatriculation()
            )))
        } else {
            Ok(())
        }
    }
}
