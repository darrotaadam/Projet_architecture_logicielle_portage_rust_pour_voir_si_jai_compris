use getset::Getters;
use jiff::civil::DateTime;

use crate::{
    error::domain::DomainError,
    model::{client::Client, contract::Contract, vehicule::Vehicule},
};

#[derive(Getters)]
pub struct DemandeReservation {
    #[getset(get = "pub")]
    contrat: Contract,
    #[getset(get = "pub")]
    client: Client,
    #[getset(get = "pub")]
    vehicule: Vehicule,
    #[getset(get = "pub")]
    contrats_du_vehicule: Vec<Contract>,
    #[getset(get = "pub")]
    aujourdhui: DateTime,
}

impl DemandeReservation {
    pub fn new(
        contrat: Contract,
        client: Client,
        vehicule: Vehicule,
        contrats_du_vehicule: Vec<Contract>,
        aujourdhui: DateTime,
    ) -> Result<Self, DomainError> {
        if contrat.get_client_id() != client.get_id() {
            return Err(DomainError::IllegalArgumentError(
                "Le client fourni ne correspond pas au contrat".to_string(),
            ));
        }
        if contrat.get_vehicule_id() != vehicule.get_immatriculation() {
            return Err(DomainError::IllegalArgumentError(
                "Le véhicule fourni ne correspond pas au contrat".to_string(),
            ));
        }
        Ok(Self {
            contrat,
            client,
            vehicule,
            contrats_du_vehicule,
            aujourdhui,
        })
    }
}
