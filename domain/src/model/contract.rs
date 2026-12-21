use jiff::civil::DateTime;

use crate::model::{
    new_type::contract_status::ContractStatus,
    new_type::{client_id::ClientId, contract_id::ContractId, immatriculation::Immatriculation},
};

pub struct Contract {
    id: ContractId,
    client_id: ClientId,
    vehicule_id: Immatriculation,
    date_debut: DateTime,
    date_fin: DateTime,
    status: ContractStatus,
}

impl Contract {
    pub fn new(
        id: ContractId,
        client_id: ClientId,
        vehicule_id: Immatriculation,
        date_debut: DateTime,
        date_fin: DateTime,
        status: Option<ContractStatus>,
    ) -> Self {
        Self {
            id,
            client_id,
            vehicule_id,
            date_debut,
            date_fin,
            status: status.unwrap_or_default(),
        }
    }
}

impl Contract {
    pub fn get_id(&self) -> &ContractId {
        &self.id
    }
    pub fn get_client_id(&self) -> &ClientId {
        &self.client_id
    }
    pub fn get_vehicule_id(&self) -> &Immatriculation {
        &self.vehicule_id
    }
    pub fn get_date_debut(&self) -> &DateTime {
        &self.date_debut
    }
    pub fn get_date_fin(&self) -> &DateTime {
        &self.date_fin
    }
    pub fn get_status(&self) -> &ContractStatus {
        &self.status
    }
}
