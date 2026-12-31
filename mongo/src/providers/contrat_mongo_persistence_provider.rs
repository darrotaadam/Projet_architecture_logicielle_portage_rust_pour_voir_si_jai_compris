use domain::{
    error::domain::DomainError,
    model::{
        contract::Contract,
        new_type::{
            client_id::ClientId, contract_id::ContractId, contract_status::StatutContrat,
            immatriculation::Immatriculation,
        },
    },
    ports::out::contract_persistence_provider::ContractPersistenceProvider,
};
use futures_util::TryStreamExt;
use mongodb::{Collection, Database, IndexModel, bson::doc, options::IndexOptions};

use crate::{entities::contrat_entity::ContratEntity, providers::collation_fr};

pub struct ContratMongoPersistenceProvider {
    collection: Collection<ContratEntity>,
}

const NOM_INDEX_CLIENT_ID_CONTRAT: &str = "clientId";
const NOM_INDEX_VEHICULE_ID_CONTRAT: &str = "vehiculeId";
const NOM_INDEX_STATUS_CONTRAT: &str = "status";

impl ContratMongoPersistenceProvider {
    pub async fn new(db: &Database) -> Result<Self, DomainError> {
        let collection = db.collection::<ContratEntity>("contrats");
        let index_client_id = IndexModel::builder()
            .keys(doc! {NOM_INDEX_CLIENT_ID_CONTRAT: 1})
            .options(
                IndexOptions::builder()
                    .name(NOM_INDEX_CLIENT_ID_CONTRAT.to_string())
                    .collation(collation_fr())
                    .build(),
            )
            .build();
        let index_vehicule_id = IndexModel::builder()
            .keys(doc! {NOM_INDEX_VEHICULE_ID_CONTRAT: 1})
            .options(
                IndexOptions::builder()
                    .name(NOM_INDEX_VEHICULE_ID_CONTRAT.to_string())
                    .collation(collation_fr())
                    .build(),
            )
            .build();

        let index_status_contrat = IndexModel::builder()
            .keys(doc! {NOM_INDEX_STATUS_CONTRAT: 1})
            .options(
                IndexOptions::builder()
                    .name(NOM_INDEX_STATUS_CONTRAT.to_string())
                    .collation(collation_fr())
                    .build(),
            )
            .build();

        collection
            .create_indexes([index_client_id, index_status_contrat, index_vehicule_id])
            .await
            .map_err(|err| DomainError::PersistenceError(Box::new(err)))?;
        Ok(Self { collection })
    }
}

#[async_trait::async_trait]
impl ContractPersistenceProvider for ContratMongoPersistenceProvider {
    async fn save(&self, contract: Contract) -> Result<Contract, DomainError> {
        let entity = ContratEntity::from(&contract);
        let saved = self
            .collection
            .find_one_and_replace(doc! {"_id": entity.id()}, &entity)
            .upsert(true)
            .return_document(mongodb::options::ReturnDocument::After)
            .await
            .map_err(|err| DomainError::PersistenceError(Box::new(err)))?
            .ok_or(DomainError::RessourceIntrouvableError)?;
        Contract::try_from(saved)
    }

    async fn find_by_id(&self, contact_id: &ContractId) -> Result<Option<Contract>, DomainError> {
        self.collection
            .find_one(doc! {"_id": contact_id.to_string()})
            .collation(collation_fr())
            .await
            .map_err(|err| DomainError::PersistenceError(Box::new(err)))?
            .map(|entity| Contract::try_from(entity))
            .transpose()
    }

    async fn find_all(&self) -> Result<Vec<Contract>, DomainError> {
        self.collection
            .find(doc! {})
            .await
            .map_err(|err| DomainError::PersistenceError(Box::new(err)))?
            .try_collect::<Vec<ContratEntity>>()
            .await
            .map_err(|err| DomainError::PersistenceError(Box::new(err)))?
            .into_iter()
            .map(|entity| Contract::try_from(entity))
            .collect()
    }

    async fn find_by_vehicle_id(
        &self,
        immatriculation: &Immatriculation,
    ) -> Result<Vec<Contract>, DomainError> {
        self.collection
            .find(doc! {NOM_INDEX_VEHICULE_ID_CONTRAT:immatriculation.to_string()})
            .collation(collation_fr())
            .await
            .map_err(|err| DomainError::PersistenceError(Box::new(err)))?
            .try_collect::<Vec<ContratEntity>>()
            .await
            .map_err(|err| DomainError::PersistenceError(Box::new(err)))?
            .into_iter()
            .map(|entity| Contract::try_from(entity))
            .collect()
    }

    async fn find_by_client_id(&self, client_id: &ClientId) -> Result<Vec<Contract>, DomainError> {
        self.collection
            .find(doc! {NOM_INDEX_CLIENT_ID_CONTRAT: client_id.to_string()})
            .collation(collation_fr())
            .await
            .map_err(|err| DomainError::PersistenceError(Box::new(err)))?
            .try_collect::<Vec<ContratEntity>>()
            .await
            .map_err(|err| DomainError::PersistenceError(Box::new(err)))?
            .into_iter()
            .map(|entity| Contract::try_from(entity))
            .collect()
    }

    async fn find_by_status(&self, status: StatutContrat) -> Result<Vec<Contract>, DomainError> {
        self.collection
            .find(doc! {NOM_INDEX_STATUS_CONTRAT: status.to_string()})
            .collation(collation_fr())
            .await
            .map_err(|err| DomainError::PersistenceError(Box::new(err)))?
            .try_collect::<Vec<ContratEntity>>()
            .await
            .map_err(|err| DomainError::PersistenceError(Box::new(err)))?
            .into_iter()
            .map(|entity| Contract::try_from(entity))
            .collect()
    }

    async fn delete_by_id(&self, id: ContractId) -> Result<(), DomainError> {
        self.collection
            .delete_one(doc! {"_id": id.to_string()})
            .collation(collation_fr())
            .await
            .map_err(|err| DomainError::PersistenceError(Box::new(err)))?;
        Ok(())
    }
}
