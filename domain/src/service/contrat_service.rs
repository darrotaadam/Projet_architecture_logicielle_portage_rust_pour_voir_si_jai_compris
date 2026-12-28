use async_trait::async_trait;
use jiff::civil::DateTime;
use uuid::Timestamp;

use crate::clock::Clock;
use crate::error::domain::DomainError;
use crate::model::client::Client;
use crate::model::contract::Contract;
use crate::model::new_type::client_id::ClientId;
use crate::model::new_type::contract_id::ContractId;
use crate::model::new_type::contract_status::StatutContrat;
use crate::model::new_type::immatriculation::Immatriculation;
use crate::model::vehicule::Vehicule;
use crate::ports::r#in::contrat_use_case::ContratUseCase;
use crate::ports::out::{
    client_persistence_provider::ClientPersistenceProvider,
    contract_persistence_provider::ContractPersistenceProvider,
    vehicule_persistence_provider::VehiculePersistenceProvider,
};
use crate::validation::contrat_validator::ContratValidator;
use crate::validation::demande_reservation::DemandeReservation;
use std::sync::Arc;
pub struct ContratService {
    contrat_persistence_provider: Arc<dyn ContractPersistenceProvider>,
    client_persitence_provider: Arc<dyn ClientPersistenceProvider>,
    vehicule_persitence_provider: Arc<dyn VehiculePersistenceProvider>,
    contrat_validator: Arc<ContratValidator>,
    clock: Arc<dyn Clock>,
}

#[async_trait]
impl ContratUseCase for ContratService {
    async fn create(&self, contrat: Contract) -> Result<Contract, DomainError> {
        let aujourdhui: DateTime = self.clock.now_local();
        let client: Client = self.trouver_client(contrat.get_client_id()).await?;
        let vehicule: Vehicule = self.trouver_vehicule(contrat.get_vehicule_id()).await?;

        let nouveau_contrat = Contract::new(
            ContractId::generate(self.clock.now()),
            *contrat.get_client_id(),
            *contrat.get_vehicule_id(),
            *contrat.get_date_debut(),
            *contrat.get_date_fin(),
            Some(StatutContrat::EnAttente),
        );

        self.valider_reservation(&nouveau_contrat, &client, &vehicule, &aujourdhui)
            .await?;
        Ok(self
            .contrat_persistence_provider
            .save(nouveau_contrat)
            .await?)
    }
}

impl ContratService {
    async fn valider_reservation(
        &self,
        contrat: &Contract,
        client: &Client,
        vehicule: &Vehicule,
        aujourdhui: &DateTime,
    ) -> Result<(), DomainError> {
        self.vehicule_persitence_provider
            .verrouiller_pour_reservation(contrat.get_vehicule_id())
            .await;
        let contrats_du_vehicule: Vec<Contract> = self
            .contrat_persistence_provider
            .find_by_vehicle_id(contrat.get_vehicule_id())
            .await?;
        Ok(self
            .contrat_validator
            .valider_reservation(DemandeReservation::new(
                contrat,
                client,
                vehicule,
                contrats_du_vehicule.iter().collect(),
                aujourdhui,
            )?)?)
    }

    async fn trouver_client(&self, id: &ClientId) -> Result<Client, DomainError> {
        Ok(self
            .client_persitence_provider
            .find_by_id(id)
            .await?
            .ok_or_else(|| DomainError::RessourceIntrouvableError)?)
    }

    async fn trouver_vehicule(&self, id: &Immatriculation) -> Result<Vehicule, DomainError> {
        Ok(self
            .vehicule_persitence_provider
            .find_by_immatriculation(id)
            .await?
            .ok_or_else(|| DomainError::RessourceIntrouvableError)?)
    }

    async fn trouver_contrat(&self, id: &ContractId) -> Result<Contract, DomainError> {
        Ok(self
            .contrat_persistence_provider
            .find_by_id(id)
            .await?
            .ok_or_else(|| DomainError::RessourceIntrouvableError)?)
    }
}
