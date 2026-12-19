use crate::{
    error::domain::DomainError,
    model::{
        contract::Contract,
        new_type::{contract_id::ContractId, immatriculation::Immatriculation},
    },
};

pub trait ContratUseCase {
    fn create(&self, contrat: Contract) -> Result<Contract, DomainError>;
    fn read(&self, id: ContractId) -> Result<Contract, DomainError>;
    fn read_all(&self) -> Result<Vec<Contract>, DomainError>;
    fn update(&self, contrat: Contract) -> Result<Contract, DomainError>;
    fn delete(&self, id: ContractId) -> Result<(), DomainError>;
    fn start(&self, id: ContractId) -> Result<Contract, DomainError>;
    fn finish(&self, id: ContractId) -> Result<Contract, DomainError>;
    fn cancel(&self, id: ContractId) -> Result<Contract, DomainError>;
    fn mark_late_contracts(&self) -> Result<Vec<Contract>, DomainError>;
    fn cancel_contracts_with_unreturned_vehicle(&self) -> Result<Vec<Contract>, DomainError>;
    fn cancel_expired_pending_contracts(&self) -> Result<Vec<Contract>, DomainError>;
    fn cancel_pending_contracts_of_damaged_vehicle(
        &self,
        immatriculation: Immatriculation,
    ) -> Result<Vec<Contract>, DomainError>;
    fn cancel_pending_contracts_of_damaged_vehicles(&self) -> Result<Vec<Contract>, DomainError>;
}
