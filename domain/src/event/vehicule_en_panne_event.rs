use jiff::civil::DateTime;

use crate::model::new_type::{
    immatriculation::{self, Immatriculation},
    vehicle_status::VehicleStatus,
};

pub struct VehiculeEnPanneEvent {
    immatriculation: Immatriculation,
    status_precedent: VehicleStatus,
    date_declaration: DateTime,
}

impl VehiculeEnPanneEvent {
    pub fn new(
        immatriculation: Immatriculation,
        status_precedent: VehicleStatus,
        date_declaration: DateTime,
    ) -> Self {
        Self {
            immatriculation,
            status_precedent,
            date_declaration,
        }
    }

    pub fn impacte_une_location_en_cours(&self) -> bool {
        self.status_precedent == VehicleStatus::EnLocation
    }
}
