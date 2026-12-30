use std::ops::Deref;

use getset::Getters;
use jiff::civil::DateTime;

use crate::{
    error::domain::DomainError,
    model::new_type::{
        client_id::ClientId, contract_id::ContractId, contract_status::StatutContrat,
        immatriculation::Immatriculation,
    },
};

#[derive(Debug, PartialEq, Getters)]
#[getset(get = "pub")]
pub struct Contract {
    id: ContractId,
    client_id: ClientId,
    vehicule_id: Immatriculation,
    date_debut: DateTime,
    date_fin: DateTime,
    status: StatutContrat,
}

impl Contract {
    pub fn new(
        id: ContractId,
        client_id: ClientId,
        vehicule_id: Immatriculation,
        date_debut: DateTime,
        date_fin: DateTime,
        status: Option<StatutContrat>,
    ) -> Self {
        Self {
            id,
            client_id,
            vehicule_id,
            date_debut,
            date_fin,
            status: status.unwrap_or_default(),
        }
    }

    pub fn en_attente(self, id: ContractId) -> Self {
        Self {
            id,
            status: StatutContrat::EnAttente,
            ..self
        }
    }
}

impl Contract {
    pub fn valider_periode(date_debut: &DateTime, date_fin: &DateTime) -> Result<(), DomainError> {
        if date_fin < date_debut {
            return Err(DomainError::IllegalArgumentError(
                "La date de fin ne peut pas être antérieure à la date de début".to_string(),
            ));
        }
        Ok(())
    }

    pub fn chevauche(
        &self,
        autre_debut: &DateTime,
        autre_fin: &DateTime,
    ) -> Result<bool, DomainError> {
        Self::valider_periode(autre_debut, autre_fin)?;
        Ok(!(self.date_debut() > autre_fin) && !(self.date_fin() < autre_debut))
    }

    pub fn bloque_le_vehicule(&self) -> bool {
        *self.status() == StatutContrat::EnAttente
            || *self.status() == StatutContrat::EnCours
            || *self.status() == StatutContrat::EnRetard
    }

    pub fn demarrer(&mut self) -> Result<(), DomainError> {
        if *self.status() != StatutContrat::EnAttente {
            return Err(DomainError::ContratNonModifiableError(
                "Seul un contrat EN_ATTENTE peut être démarré".to_string(),
                self.id().clone(),
            ));
        }
        Ok(self.status = StatutContrat::EnCours)
    }

    pub fn terminer(&mut self) -> Result<(), DomainError> {
        if *self.status() != StatutContrat::EnCours && *self.status() != StatutContrat::EnRetard {
            return Err(DomainError::ContratNonModifiableError(
                "Seul un contrat EN_COURS ou EN_RETARD peut être terminé".to_string(),
                self.id().clone(),
            ));
        }
        Ok(self.status = StatutContrat::Termine)
    }

    pub fn marquer_en_retard(&mut self, date_actuelle: DateTime) {
        if (*self.status() == StatutContrat::EnCours && date_actuelle > *self.date_fin()) {
            self.status = StatutContrat::EnRetard
        }
    }

    pub fn annuler(&mut self) -> Result<(), DomainError> {
        match *self.status() {
            StatutContrat::Annule => Ok(()),
            StatutContrat::Termine => Err(DomainError::ContratNonModifiableError(
                "Un contrat déjà TERMINE ne peut pas être annulé".to_string(),
                self.id().clone(),
            )),
            StatutContrat::EnCours | StatutContrat::EnRetard => {
                Err(DomainError::ContratNonModifiableError(
                    "Un contrat en cours ou en retard ne peut pas être simplement annulé"
                        .to_string(),
                    self.id().clone(),
                ))
            }
            StatutContrat::EnAttente => Ok(self.status = StatutContrat::Annule),
        }
    }

    pub fn modifier_details(
        self,
        client_id: ClientId,
        vehicule_id: Immatriculation,
        date_debut: DateTime,
        date_fin: DateTime,
    ) -> Result<Self, DomainError> {
        if *self.status() != StatutContrat::EnAttente {
            return Err(DomainError::ContratNonModifiableError(
                "Seul un contrat EN_ATTENTE peut être modifié".to_string(),
                self.id().clone(),
            ));
        }
        Self::valider_periode(&date_debut, &date_fin)?;
        Ok(Contract::new(
            self.id,
            client_id,
            vehicule_id,
            date_debut,
            date_fin,
            Some(self.status),
        ))
    }
}
