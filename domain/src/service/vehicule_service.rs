use crate::ports::out::{
    contract_persistence_provider::ContractPersistenceProvider,
    vehicule_event_publisher::VehiculeEventPublisher,
    vehicule_persistence_provider::VehiculePersistenceProvider,
};
use crate::validation::vehicule_validator::VehiculeValidator;
use crate::{clock::Clock, service::STATUTS_CONTRAT_ACTIFS};
use std::sync::Arc;

pub(crate) struct VehiculeService {
    vehicule_persistence_provider: Arc<dyn VehiculePersistenceProvider>,
    contract_persistence_provider: Arc<dyn ContractPersistenceProvider>,
    vehicule_event_publisher: Arc<dyn VehiculeEventPublisher>,
    validator: VehiculeValidator,
    clock: Arc<dyn Clock>,
}
