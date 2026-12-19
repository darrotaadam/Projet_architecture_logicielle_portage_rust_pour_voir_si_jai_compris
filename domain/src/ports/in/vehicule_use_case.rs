use crate::error::domain::DomainError;
use crate::model::vehicule::Vehicule;
pub trait VehiculeUseCase {
    fn create(&self, vehicule: Vehicule) -> Result<Vehicule, DomainError>;
}
