use crate::clock::Clock;
use std::sync::Arc;
pub(crate) struct ClientService {
    persistence_provider: Arc<dyn ClientPersistenceProvider>,
    contract_persistence_provider: Arc<dyn ContractPersistenceProvider>,
    clock: Arc<dyn Clock>,
    validator: ClientValidator,
}
