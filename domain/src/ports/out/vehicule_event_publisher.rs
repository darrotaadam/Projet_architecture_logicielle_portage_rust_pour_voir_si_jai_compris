use crate::error::domain::DomainError;
use crate::event::vehicule_en_panne_event::VehiculeEnPanneEvent;

#[async_trait::async_trait]
pub trait VehiculeEventPublisher {
    async fn publish(&self, event: VehiculeEnPanneEvent) -> Result<(), DomainError>;
}
