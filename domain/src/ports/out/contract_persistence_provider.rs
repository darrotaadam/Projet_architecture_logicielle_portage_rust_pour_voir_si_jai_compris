use crate::{
    error::domain::DomainError,
    model::{
        contract::Contract,
        contract_status::ContractStatus,
        new_type::{
            client_id::ClientId, contract_id::ContractId, immatriculation::Immatriculation,
        },
    },
};

pub trait ContractPersistenceProvider {
    fn save(&self, contract: Contract) -> Result<Contract, DomainError>;
    fn find_by_id(&self, contact_id: &ContractId) -> Result<Option<Contract>, DomainError>;
    fn find_all(&self) -> Result<Vec<Contract>, DomainError>;
    fn find_by_vehicle_id(
        &self,
        immatriculation: &Immatriculation,
    ) -> Result<Vec<Contract>, DomainError>;
    fn find_by_client_id(&self, client_id: &ClientId) -> Result<Vec<Contract>, DomainError>;
    fn find_by_status(&self, status: &ContractStatus) -> Result<Vec<Contract>, DomainError>;
    fn delete(&self, contract: Contract) -> Result<(), DomainError>;
}
