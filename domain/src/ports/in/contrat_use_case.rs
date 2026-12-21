use crate::{
    error::domain::DomainError,
    model::{
        contract::Contract,
        new_type::{contract_id::ContractId, immatriculation::Immatriculation},
    },
};

#[async_trait::async_trait]
pub trait ContratUseCase: Send + Sync {
    async fn create(&self, contrat: Contract) -> Result<Contract, DomainError>;
    async fn read(&self, id: &ContractId) -> Result<Contract, DomainError>;
    async fn read_all(&self) -> Result<Vec<Contract>, DomainError>;
    async fn update(&self, contrat: Contract) -> Result<Contract, DomainError>;
    async fn delete(&self, id: ContractId) -> Result<(), DomainError>;
    async fn start(&self, id: ContractId) -> Result<Contract, DomainError>;
    async fn finish(&self, id: ContractId) -> Result<Contract, DomainError>;
    async fn cancel(&self, id: ContractId) -> Result<Contract, DomainError>;
    async fn mark_late_contracts(&self) -> Result<Vec<Contract>, DomainError>;
    async fn cancel_contracts_with_unreturned_vehicle(&self) -> Result<Vec<Contract>, DomainError>;
    async fn cancel_expired_pending_contracts(&self) -> Result<Vec<Contract>, DomainError>;
    async fn cancel_pending_contracts_of_damaged_vehicle(
        &self,
        immatriculation: Immatriculation,
    ) -> Result<Vec<Contract>, DomainError>;
    async fn cancel_pending_contracts_of_damaged_vehicles(
        &self,
    ) -> Result<Vec<Contract>, DomainError>;
}
