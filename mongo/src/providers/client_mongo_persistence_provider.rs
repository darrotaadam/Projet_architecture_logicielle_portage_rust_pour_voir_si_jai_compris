use crate::entities::client_entity::ClientEntity;
use async_trait::async_trait;
use domain::{
    error::domain::DomainError,
    model::{
        client::Client,
        new_type::{client_id::ClientId, num_permis::NumPermis},
    },
    ports::out::client_persistence_provider::ClientPersistenceProvider,
};
use futures_util::stream::TryStreamExt;
use jiff::civil::DateTime;
use mongodb::{
    Collection, Database, IndexModel,
    bson::doc,
    error::{ErrorKind, WriteFailure},
    options::{Collation, CollationStrength, IndexOptions, ReturnDocument},
};
pub struct ClientMongoPersistenceProvider {
    collection: Collection<ClientEntity>,
}

const NOM_INDEX_IDENTITE_CLIENT: &str = "identite";
const NOM_INDEX_NUM_PERSMIS_CLIENT: &str = "numPermis";

fn collation_fr() -> Collation {
    Collation::builder()
        .locale("fr".to_string())
        .strength(CollationStrength::Secondary)
        .build()
}

const DUPLICATE_KEY_ERROR: i32 = 11000;
fn map_persistence_error(e: mongodb::error::Error, client: &Client) -> DomainError {
    let doublon = match e.kind.as_ref() {
        ErrorKind::Write(WriteFailure::WriteError(w_err)) if w_err.code == DUPLICATE_KEY_ERROR => {
            Some(&w_err.message)
        }
        ErrorKind::Command(c_err) if c_err.code == DUPLICATE_KEY_ERROR => Some(&c_err.message),
        _ => None,
    };

    match doublon {
        Some(msg) if msg.contains(&format!("index: {NOM_INDEX_NUM_PERSMIS_CLIENT}")) => {
            DomainError::PermisDejaUtiliseError(client.num_permis().clone())
        }
        Some(msg) if msg.contains(&format!("index: {NOM_INDEX_IDENTITE_CLIENT}")) => {
            DomainError::ClientDejaExistantError(client.id().clone())
        }
        _ => DomainError::PersistenceError(Box::new(e)),
    }
}

impl ClientMongoPersistenceProvider {
    pub async fn new(db: &Database) -> Result<Self, DomainError> {
        let collection: Collection<ClientEntity> = db.collection::<ClientEntity>("clients");
        let num_permis = IndexModel::builder()
            .keys(doc! {NOM_INDEX_NUM_PERSMIS_CLIENT: 1})
            .options(
                IndexOptions::builder()
                    .name(NOM_INDEX_NUM_PERSMIS_CLIENT.to_string())
                    .unique(true)
                    .build(),
            )
            .build();
        let identite = IndexModel::builder()
            .keys(doc! {"nom":1, "prenom": 1, "dateNaissance": 1})
            .options(
                IndexOptions::builder()
                    .name(NOM_INDEX_IDENTITE_CLIENT.to_string())
                    .unique(true)
                    .collation(collation_fr())
                    .build(),
            )
            .build();
        collection
            .create_indexes([num_permis, identite])
            .await
            .map_err(|e| DomainError::PersistenceError(Box::new(e)))?;
        Ok(Self { collection })
    }
}

#[async_trait]
impl ClientPersistenceProvider for ClientMongoPersistenceProvider {
    async fn save(&self, client: Client) -> Result<Client, DomainError> {
        let entity = ClientEntity::from(&client);
        self.collection
            .find_one_and_replace(doc! {"_id": entity.id()}, &entity)
            .upsert(true)
            .return_document(ReturnDocument::After)
            .await
            .map_err(|e| map_persistence_error(e, &client))?
            .ok_or(DomainError::RessourceIntrouvableError)?
            .try_into()
    }

    async fn find_by_id(&self, id: &ClientId) -> Result<Option<Client>, DomainError> {
        let entity_id = id.to_string();
        self.collection
            .find_one(doc! {"_id": &entity_id})
            .collation(collation_fr())
            .await
            .map_err(|e| DomainError::PersistenceError(Box::new(e)))?
            .map(|entity| Client::try_from(entity))
            .transpose()
    }

    async fn find_all(&self) -> Result<Vec<Client>, DomainError> {
        let entites: Vec<ClientEntity> = self
            .collection
            .find(doc! {})
            .await
            .map_err(|err| DomainError::PersistenceError(Box::new(err)))?
            .try_collect()
            .await
            .map_err(|err| DomainError::PersistenceError(Box::new(err)))?;

        entites
            .into_iter()
            .map(|entity| Client::try_from(entity))
            .collect()
    }

    async fn find_by_identity(
        &self,
        nom: &String,
        prenom: &String,
        date_naissance: &DateTime,
    ) -> Result<Option<Client>, DomainError> {
        self.collection
            .find_one(doc! {"nom":nom, "prenom": prenom, "dateNaissance": date_naissance.date().to_string()})
            .collation(collation_fr())
            .await
            .map_err(|err| DomainError::PersistenceError(Box::new(err)))?
            .map(Client::try_from)
            .transpose()
    }

    async fn find_by_num_permis(
        &self,
        num_permis: &NumPermis,
    ) -> Result<Option<Client>, DomainError> {
        self.collection
            .find_one(doc! {"numPermis": num_permis.to_string()})
            .collation(collation_fr())
            .await
            .map_err(|err| DomainError::PersistenceError(Box::new(err)))?
            .map(Client::try_from)
            .transpose()
    }

    async fn delete_by_id(&self, client: ClientId) -> Result<(), DomainError> {
        self.collection
            .delete_one(doc! {"_id": client.to_string()})
            .collation(collation_fr())
            .await
            .map_err(|err| DomainError::PersistenceError(Box::new(err)))?;
        Ok(())
    }
}
