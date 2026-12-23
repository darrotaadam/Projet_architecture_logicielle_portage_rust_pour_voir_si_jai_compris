use crate::{
    error::domain::DomainError,
    model::{new_type::immatriculation::Immatriculation, vehicule::Vehicule},
};

#[async_trait::async_trait]
pub trait VehiculePersistenceProvider: Send + Sync {
    // échoue si le vehicule existe déjà
    async fn create(&self, vehicule: Vehicule) -> Result<Vehicule, DomainError>;
    // met à jour un véhicule existant
    async fn save(&self, vehicule: Vehicule) -> Result<Vehicule, DomainError>;
    async fn verrouiller_pour_reservation(
        &self,
        immatriculation: &Immatriculation,
    ) -> Result<(), DomainError>;
    async fn find_by_immatriculation(
        &self,
        immatriculation: &Immatriculation,
    ) -> Result<Option<Vehicule>, DomainError>;
    async fn find_all(&self) -> Result<Vec<Vehicule>, DomainError>;
    async fn delete_by_immatriculation(
        &self,
        immatriculation: Immatriculation,
    ) -> Result<(), DomainError>;
}
