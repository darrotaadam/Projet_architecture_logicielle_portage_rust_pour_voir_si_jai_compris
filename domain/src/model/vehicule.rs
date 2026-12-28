use jiff::civil::DateTime;

use crate::{
    error::domain::DomainError,
    model::new_type::{
        immatriculation::Immatriculation,
        vehicle_status::StatutVehicule::{self, Disponible},
    },
};
#[derive(Debug, Clone, PartialEq)]
pub struct Vehicule {
    immatriculation: Immatriculation,
    marque: String,
    modele: String,
    motorisation: String,
    couleur: String,
    date_acquisition: DateTime,
    status: StatutVehicule,
}

impl Vehicule {
    pub fn new(
        immatriculation: Immatriculation,
        marque: String,
        modele: String,
        motorisation: String,
        couleur: String,
        date_acquisition: DateTime,
        status: StatutVehicule,
    ) -> Self {
        Self {
            immatriculation,
            marque,
            modele,
            motorisation,
            couleur,
            date_acquisition,
            status,
        }
    }
}

impl Vehicule {
    pub fn get_immatriculation(&self) -> &Immatriculation {
        &self.immatriculation
    }
    pub fn get_marque(&self) -> &String {
        &self.marque
    }
    pub fn get_modele(&self) -> &String {
        &self.marque
    }
    pub fn get_motorisation(&self) -> &String {
        &self.motorisation
    }
    pub fn get_couleur(&self) -> &String {
        &self.couleur
    }
    pub fn get_date_acquisition(&self) -> &DateTime {
        &self.date_acquisition
    }
    pub fn get_status(&self) -> &StatutVehicule {
        &self.status
    }
}

impl Vehicule {
    fn set_marque(&mut self, marque: String) -> &mut Self {
        self.marque = marque;
        self
    }
    fn set_modele(&mut self, modele: String) -> &mut Self {
        self.modele = modele;
        self
    }
    fn set_motorisation(&mut self, motorisation: String) -> &mut Self {
        self.motorisation = motorisation;
        self
    }
    fn set_couleur(&mut self, couleur: String) -> &mut Self {
        self.couleur = couleur;
        self
    }
    fn set_date_acquisition(&mut self, date_acquisition: DateTime) -> &mut Self {
        self.date_acquisition = date_acquisition;
        self
    }
    fn set_status(&mut self, status: StatutVehicule) {
        self.status = status
    }
}

impl Vehicule {
    pub fn peut_etre_loue(&self) -> bool {
        self.get_status() != &StatutVehicule::EnPanne
    }

    pub fn demarer_location(&mut self) -> Result<(), DomainError> {
        match self.get_status() {
            StatutVehicule::EnPanne => Err(DomainError::VehiculeEnPanneError(
                self.get_immatriculation().clone(),
            )),
            StatutVehicule::EnLocation => Err(DomainError::VehiculeDejaLoueError(
                self.get_immatriculation().clone(),
            )),
            Disponible => Ok(self.set_status(StatutVehicule::EnLocation)),
        }
    }

    pub fn terminer_location(&mut self) -> Result<(), DomainError> {
        if self.get_status() == &StatutVehicule::EnLocation {
            Err(DomainError::VehiculePasEnLocationError(
                self.get_immatriculation().clone(),
            ))
        } else {
            Ok(self.set_status(StatutVehicule::Disponible))
        }
    }

    pub fn declarer_en_panne(&mut self) {
        self.set_status(StatutVehicule::EnPanne);
    }

    pub fn remettre_disponible(&mut self) -> Result<(), DomainError> {
        if self.get_status() == &StatutVehicule::EnLocation {
            Err(DomainError::VehiculeEnLocationError(
                self.get_immatriculation().clone(),
            ))
        } else {
            Ok(self.set_status(StatutVehicule::Disponible))
        }
    }

    pub fn modifier_caracteristiques(
        &mut self,
        marque: String,
        model: String,
        motorisation: String,
        couleur: String,
        date_acquisition: DateTime,
    ) {
        self.set_marque(marque)
            .set_modele(model)
            .set_motorisation(motorisation)
            .set_couleur(couleur)
            .set_date_acquisition(date_acquisition);
    }
}
