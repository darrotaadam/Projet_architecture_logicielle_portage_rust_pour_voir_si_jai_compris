use async_trait::async_trait;

use crate::{
    error::domain::DomainError,
    model::{
        contract::Contract,
        new_type::contract_status::ContractStatus,
        new_type::{
            client_id::ClientId, contract_id::ContractId, immatriculation::Immatriculation,
        },
    },
};

#[async_trait::async_trait]
pub trait ContractPersistenceProvider: Sync + Send {
    async fn save(&self, contract: Contract) -> Result<Contract, DomainError>;
    async fn find_by_id(&self, contact_id: &ContractId) -> Result<Option<Contract>, DomainError>;
    async fn find_all(&self) -> Result<Vec<Contract>, DomainError>;
    async fn find_by_vehicle_id(
        &self,
        immatriculation: &Immatriculation,
    ) -> Result<Vec<Contract>, DomainError>;
    async fn find_by_client_id(&self, client_id: &ClientId) -> Result<Vec<Contract>, DomainError>;
    async fn find_by_status(&self, status: &ContractStatus) -> Result<Vec<Contract>, DomainError>;
    async fn delete(&self, contract: Contract) -> Result<(), DomainError>;
}
