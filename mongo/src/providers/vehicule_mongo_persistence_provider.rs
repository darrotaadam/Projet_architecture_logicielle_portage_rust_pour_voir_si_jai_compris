use async_trait::async_trait;
use domain::{
    error::domain::DomainError, model::vehicule::Vehicule,
    ports::out::vehicule_persistence_provider::VehiculePersistenceProvider,
};
use futures_util::future::err;
use mongodb::{Collection, Database, IndexModel, bson::doc, options::IndexOptions};

use crate::{entities::vehicule_entity::VehiculeEntity, providers::collation_fr};

pub struct VehiculeMongoPersistenceProvider {
    collection: Collection<VehiculeEntity>,
}

const NOM_INDEX_IMMATRICULATION_VEHICULE: &str = "immatriculation";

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
}
