use crate::error::domain::DomainError;
use crate::event::vehicule_en_panne_event::VehiculeEnPanneEvent;

#[async_trait::async_trait]
pub trait VehiculeEventPublisher: Send + Sync {
    async fn publish(&self, event: VehiculeEnPanneEvent) -> Result<(), DomainError>;
}
