use getset::Getters;
use jiff::civil::DateTime;

use crate::{
    error::domain::DomainError,
    model::{client::Client, contract::Contract, vehicule::Vehicule},
};

#[derive(Getters)]
pub struct DemandeReservation<'a> {
    #[getset(get = "pub")]
    contrat: &'a Contract,
    #[getset(get = "pub")]
    client: &'a Client,
    #[getset(get = "pub")]
    vehicule: &'a Vehicule,
    #[getset(get = "pub")]
    contrats_du_vehicule: Vec<&'a Contract>,
    #[getset(get = "pub")]
    aujourdhui: &'a DateTime,
}

impl<'a> DemandeReservation<'a> {
    pub fn new(
        contrat: &'a Contract,
        client: &'a Client,
        vehicule: &'a Vehicule,
        contrats_du_vehicule: Vec<&'a Contract>,
        aujourdhui: &'a DateTime,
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
