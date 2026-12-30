use domain::{
    error::domain::DomainError,
    model::{
        new_type::{immatriculation::Immatriculation, vehicle_status::StatutVehicule},
        vehicule::Vehicule,
    },
};
use getset::Getters;
use jiff::civil::DateTime;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Getters)]
#[getset(get = "pub")]
#[serde(rename_all = "camelCase")]
pub struct VehiculeEntity {
    #[serde(rename = "_id")]
    immatriculation: String,
    marque: String,
    modele: String,
    motorisation: String,
    couleur: String,
    date_aquisition: String,
    status: String,
}

impl From<&Vehicule> for VehiculeEntity {
    fn from(vehicule: &Vehicule) -> Self {
        Self {
            immatriculation: vehicule.immatriculation().to_string(),
            marque: vehicule.marque().clone(),
            modele: vehicule.modele().clone(),
            motorisation: vehicule.motorisation().clone(),
            couleur: vehicule.couleur().clone(),
            date_aquisition: vehicule.date_acquisition().date().to_string(),
            status: vehicule.status().to_string(),
        }
    }
}

impl TryFrom<VehiculeEntity> for Vehicule {
    type Error = DomainError;

    fn try_from(entity: VehiculeEntity) -> Result<Self, Self::Error> {
        let immatriculation: Immatriculation =
            Immatriculation::new(entity.immatriculation().clone())?;
        let date_acquisition: DateTime = entity
            .date_aquisition()
            .parse()
            .map_err(|err| DomainError::PersistenceError(Box::new(err)))?;
        let status: StatutVehicule = entity
            .status()
            .parse()
            .map_err(|err| DomainError::PersistenceError(Box::new(err)))?;
        Ok(Vehicule::new(
            immatriculation,
            entity.marque,
            entity.modele,
            entity.motorisation,
            entity.couleur,
            date_acquisition,
            status,
        ))
    }
}
