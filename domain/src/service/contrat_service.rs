use crate::ports::out::{
    client_persistence_provider::ClientPersistenceProvider,
    contract_persistence_provider::ContractPersistenceProvider,
    vehicule_persistence_provider::VehiculePersistenceProvider,
};
use crate::validation::contrat_validator::ContratValidator;
use std::sync::Arc;
pub struct ContratService {
    contrat_persistence_provider: Arc<dyn ContractPersistenceProvider>,
    client_persitence_provider: Arc<dyn ClientPersistenceProvider>,
    vehicule_persitence_provider: Arc<dyn VehiculePersistenceProvider>,
    contrat_validator: Arc<ContratValidator>,
}
