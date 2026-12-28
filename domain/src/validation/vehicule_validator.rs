use jiff::{civil::DateTime, tz::Dst::No};
use std::fs::exists;
use std::sync::Arc;

use crate::{
    clock::Clock,
    error::domain::DomainError,
    model::{new_type::immatriculation::Immatriculation, vehicule::Vehicule},
};

pub struct VehiculeValidator {
    clock: Arc<dyn Clock>,
}

impl VehiculeValidator {
    pub fn valider_unicite_immatriculation(
        &self,
        vehicule: &Vehicule,
        vehicule_existant: Option<&Vehicule>,
    ) -> Result<(), DomainError> {
        match vehicule_existant.filter(|existant| {
            vehicule != *existant
                && vehicule.get_immatriculation() == existant.get_immatriculation()
        }) {
            Some(vehicule_correspondant) => Err(DomainError::VehiculeDejaExistantError(
                vehicule_correspondant.get_immatriculation().clone(),
            )),
            None => Ok(()),
        }
    }

    pub fn valider_louable(&self, vehicule: &Vehicule) -> Result<(), DomainError> {
        match vehicule.peut_etre_loue() {
            false => Err(DomainError::VehiculeEnPanneError(
                vehicule.get_immatriculation().clone(),
            )),
            true => Ok(()),
        }
    }

    pub fn valider_date_acquisition(&self, date_acquisition: &DateTime) -> Result<(), DomainError> {
        if date_acquisition > &self.clock.now_local() {
            Err(DomainError::DateDeNaissanceFutureError(
                date_acquisition.clone(),
            ))
        } else {
            Ok(())
        }
    }
}
