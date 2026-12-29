use domain::{
    error::domain::DomainError,
    model::{
        client::Client,
        new_type::{client_id::ClientId, num_permis::NumPermis},
    },
};
use getset::Getters;
use jiff::civil::DateTime;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Getters, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
#[getset(get = "pub")]
pub struct ClientEntity {
    #[serde(rename = "_id")]
    id: String,
    prenom: String,
    nom: String,
    date_naissance: String,
    num_permis: String,
    adresse: String,
}

impl From<&Client> for ClientEntity {
    fn from(client: &Client) -> Self {
        Self {
            id: client.get_id().to_string(),
            prenom: client.get_prenom().clone(),
            nom: client.get_nom().clone(),
            date_naissance: client.get_date_naissance().date().to_string(),
            num_permis: client.get_num_permis().to_string(),
            adresse: client.get_adresse().clone(),
        }
    }
}

impl TryFrom<ClientEntity> for Client {
    type Error = DomainError;

    fn try_from(entity: ClientEntity) -> Result<Self, Self::Error> {
        let id: Uuid = entity
            .id()
            .parse()
            .map_err(|err| DomainError::PersistenceError(Box::new(err)))?;
        let date: DateTime = entity
            .date_naissance()
            .parse()
            .map_err(|err| DomainError::PersistenceError(Box::new(err)))?;
        Ok(Client::new(
            ClientId(id),
            entity.prenom,
            entity.nom,
            date,
            NumPermis(entity.num_permis),
            entity.adresse,
        ))
    }
}
