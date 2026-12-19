use crate::error::domain::DomainError;
use crate::model::new_type::immatriculation::Immatriculation;
use crate::model::vehicule::Vehicule;

pub trait VehiculeUseCase {
    fn create(&self, vehicule: Vehicule) -> Result<Vehicule, DomainError>;
    fn read(&self, immatriculation: Immatriculation) -> Result<Vehicule, DomainError>;
    fn read_all(&self) -> Result<Vec<Vehicule>, DomainError>;
    fn update(&self, vehicule: Vehicule) -> Result<Vehicule, DomainError>;
    fn delete(&self, immatriculation: Immatriculation) -> Result<(), DomainError>;
    fn declare_damaged(&self, immatriculation: Immatriculation) -> Result<Vehicule, DomainError>;
    fn declare_repaired(&self, immatriculation: Immatriculation) -> Result<Vehicule, DomainError>;
}
