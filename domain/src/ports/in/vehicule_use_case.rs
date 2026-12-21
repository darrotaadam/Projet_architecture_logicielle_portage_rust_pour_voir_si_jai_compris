use crate::error::domain::DomainError;
use crate::model::new_type::immatriculation::Immatriculation;
use crate::model::vehicule::Vehicule;

#[async_trait::async_trait]
pub trait VehiculeUseCase: Send + Sync {
    async fn create(&self, vehicule: Vehicule) -> Result<Vehicule, DomainError>;
    async fn read(&self, immatriculation: &Immatriculation) -> Result<Vehicule, DomainError>;
    async fn read_all(&self) -> Result<Vec<Vehicule>, DomainError>;
    async fn update(&self, vehicule: Vehicule) -> Result<Vehicule, DomainError>;
    async fn delete(&self, immatriculation: Immatriculation) -> Result<(), DomainError>;
    async fn declare_damaged(
        &self,
        immatriculation: Immatriculation,
    ) -> Result<Vehicule, DomainError>;
    async fn declare_repaired(
        &self,
        immatriculation: Immatriculation,
    ) -> Result<Vehicule, DomainError>;
}
