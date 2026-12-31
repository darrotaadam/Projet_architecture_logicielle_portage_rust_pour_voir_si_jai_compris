use async_trait::async_trait;
use domain::{
    error::domain::DomainError,
    model::{new_type::immatriculation::Immatriculation, vehicule::Vehicule},
    ports::out::vehicule_persistence_provider::VehiculePersistenceProvider,
};
use futures_util::TryStreamExt;
use mongodb::{
    Collection, Database, IndexModel,
    bson::doc,
    error::{ErrorKind, WriteFailure},
    options::IndexOptions,
};

use crate::{entities::vehicule_entity::VehiculeEntity, providers::collation_fr};

pub struct VehiculeMongoPersistenceProvider {
    collection: Collection<VehiculeEntity>,
}
const CHAMP_VERROU_RESERVATION: &str = "verrouReservation";
const NOM_INDEX_IMMATRICULATION_VEHICULE: &str = "immatriculation";

const DUPLICATE_KEY_ERROR: i32 = 11000;
fn map_persistence_error(e: mongodb::error::Error, vehicule: &Vehicule) -> DomainError {
    let doublon = match e.kind.as_ref() {
        ErrorKind::Write(WriteFailure::WriteError(w_err)) if w_err.code == DUPLICATE_KEY_ERROR => {
            Some(&w_err.message)
        }
        ErrorKind::Command(c_err) if c_err.code == DUPLICATE_KEY_ERROR => Some(&c_err.message),
        _ => None,
    };

    match doublon {
        Some(msg) if msg.contains(&format!("index: {NOM_INDEX_IMMATRICULATION_VEHICULE}")) => {
            DomainError::VehiculeDejaExistantError(vehicule.immatriculation().clone())
        }

        _ => DomainError::PersistenceError(Box::new(e)),
    }
}

impl VehiculeMongoPersistenceProvider {
    pub async fn new(db: &Database) -> Result<Self, DomainError> {
        let collection: Collection<VehiculeEntity> = db.collection::<VehiculeEntity>("vehicules");
        let immatriculation = IndexModel::builder()
            .keys(doc! {NOM_INDEX_IMMATRICULATION_VEHICULE: 1})
            .options(
                IndexOptions::builder()
                    .name(NOM_INDEX_IMMATRICULATION_VEHICULE.to_string())
                    .unique(true)
                    .build(),
            )
            .build();

        collection
            .create_index(immatriculation)
            .await
            .map_err(|err| DomainError::PersistenceError(Box::new(err)))?;
        Ok(Self { collection })
    }
}

fn erreur_create(e: mongodb::error::Error, vehicule: &Vehicule) -> DomainError {
    match e.kind.as_ref() {
        ErrorKind::Write(WriteFailure::WriteError(w)) if w.code == 11000 => {
            DomainError::VehiculeDejaExistantError(vehicule.immatriculation().clone())
        }
        _ => DomainError::PersistenceError(Box::new(e)),
    }
}

#[async_trait]
impl VehiculePersistenceProvider for VehiculeMongoPersistenceProvider {
    async fn create(&self, vehicule: Vehicule) -> Result<Vehicule, DomainError> {
        let entity = VehiculeEntity::from(&vehicule);
        self.collection
            .insert_one(&entity)
            .await
            .map_err(|err| erreur_create(err, &vehicule))?;
        let inserted: VehiculeEntity = self
            .collection
            .find_one(doc! {"_id": entity.immatriculation()})
            .collation(collation_fr())
            .await
            .map_err(|err| DomainError::PersistenceError(Box::new(err)))?
            .ok_or(DomainError::RessourceIntrouvableError)?;
        Vehicule::try_from(inserted)
    }

    async fn save(&self, vehicule: Vehicule) -> Result<Vehicule, DomainError> {
        let entity = VehiculeEntity::from(&vehicule);
        let saved = self
            .collection
            .find_one_and_replace(doc! {"_id": entity.immatriculation()}, &entity)
            .upsert(true)
            .return_document(mongodb::options::ReturnDocument::After)
            .await
            .map_err(|err| map_persistence_error(err, &vehicule))?
            .ok_or(DomainError::RessourceIntrouvableError)?;
        Vehicule::try_from(saved)
    }

    async fn verrouiller_pour_reservation(
        &self,
        immatriculation: &Immatriculation,
    ) -> Result<(), DomainError> {
        let update_result = self
            .collection
            .update_one(
                doc! {"_id": immatriculation.to_string()},
                doc! {"$inc": { CHAMP_VERROU_RESERVATION : 1} },
            )
            .await
            .map_err(|err| DomainError::PersistenceError(Box::new(err)))?;

        if update_result.matched_count == 0 {
            return Err(DomainError::RessourceIntrouvableError);
        }
        Ok(())
    }

    async fn find_by_immatriculation(
        &self,
        immatriculation: &Immatriculation,
    ) -> Result<Option<Vehicule>, DomainError> {
        self.collection
            .find_one(doc! {"_id": immatriculation.to_string()})
            .collation(collation_fr())
            .await
            .map_err(|err| DomainError::PersistenceError(Box::new(err)))?
            .map(|e| Vehicule::try_from(e))
            .transpose()
    }

    async fn find_all(&self) -> Result<Vec<Vehicule>, DomainError> {
        let entities: Vec<VehiculeEntity> = self
            .collection
            .find(doc! {})
            .await
            .map_err(|err| DomainError::PersistenceError(Box::new(err)))?
            .try_collect()
            .await
            .map_err(|err| DomainError::PersistenceError(Box::new(err)))?;

        entities
            .into_iter()
            .map(|entity| Vehicule::try_from(entity))
            .collect()
    }

    async fn delete_by_immatriculation(
        &self,
        immatriculation: Immatriculation,
    ) -> Result<(), DomainError> {
        self.collection
            .delete_one(doc! {"_id": immatriculation.to_string()})
            .collation(collation_fr())
            .await
            .map_err(|err| DomainError::PersistenceError(Box::new(err)))?;
        Ok(())
    }
}
