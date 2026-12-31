use std::str::FromStr;

use domain::{
    error::domain::DomainError,
    model::{
        contract::Contract,
        new_type::{
            client_id::ClientId, contract_id::ContractId, contract_status::StatutContrat,
            immatriculation::Immatriculation,
        },
    },
};
use getset::Getters;
use jiff::civil::DateTime;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Getters)]
#[getset(get = "pub")]
#[serde(rename_all = "camelCase")]
pub struct ContratEntity {
    #[serde(rename = "_id")]
    id: String,
    client_id: String,
    vehicule_id: String,
    date_debut: String,
    date_fin: String,
    status: String,
}

impl From<&Contract> for ContratEntity {
    fn from(contract: &Contract) -> Self {
        Self {
            id: contract.id().to_string(),
            client_id: contract.client_id().to_string(),
            vehicule_id: contract.vehicule_id().to_string(),
            date_debut: contract.date_debut().date().to_string(),
            date_fin: contract.date_fin().date().to_string(),
            status: contract.status().to_string(),
        }
    }
}

impl TryFrom<ContratEntity> for Contract {
    type Error = DomainError;

    fn try_from(entity: ContratEntity) -> Result<Self, Self::Error> {
        let id: ContractId = ContractId::new(&entity.id())?;
        let client_id: ClientId = ClientId::new(&entity.client_id())?;
        let vehicule_id: Immatriculation = Immatriculation::new(entity.vehicule_id().to_string())?;
        let date_debut: DateTime = entity
            .date_debut()
            .parse()
            .map_err(|err| DomainError::PersistenceError(Box::new(err)))?;
        let date_fin: DateTime = entity
            .date_fin()
            .parse()
            .map_err(|err| DomainError::PersistenceError(Box::new(err)))?;
        let status: StatutContrat = StatutContrat::from_str(entity.status())
            .map_err(|err| DomainError::PersistenceError(Box::new(err)))?;

        Ok(Contract::new(
            id,
            client_id,
            vehicule_id,
            date_debut,
            date_fin,
            Some(status),
        ))
    }
}
