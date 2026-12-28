use crate::clock::Clock;
use crate::error::domain::DomainError;
use crate::model::client::Client;
use crate::model::contract::Contract;
use crate::model::new_type::client_id::ClientId;
use crate::model::new_type::contract_id::ContractId;
use crate::model::new_type::contract_status::StatutContrat;
use crate::model::new_type::immatriculation::Immatriculation;
use crate::model::new_type::vehicle_status::StatutVehicule;
use crate::model::vehicule::{self, Vehicule};
use crate::ports::r#in::contrat_use_case::ContratUseCase;
use crate::ports::out::{
    client_persistence_provider::ClientPersistenceProvider,
    contract_persistence_provider::ContractPersistenceProvider,
    vehicule_persistence_provider::VehiculePersistenceProvider,
};
use crate::service::DELAI_TOLERE_AVANT_ANNULATION_JOURS;
use crate::validation::contrat_validator::ContratValidator;
use crate::validation::demande_reservation::DemandeReservation;
use async_trait::async_trait;
use jiff::Span;
use jiff::civil::DateTime;

use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::iter::Map;
use std::sync::Arc;
use uuid::Timestamp;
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

        let nouveau_contrat = Contract::en_attente(contrat, ContractId::generate(self.clock.now()));

        self.valider_reservation(&nouveau_contrat, &client, &vehicule, &aujourdhui)
            .await?;
        Ok(self
            .contrat_persistence_provider
            .save(nouveau_contrat)
            .await?)
    }

    async fn read(&self, id: &ContractId) -> Result<Contract, DomainError> {
        self.trouver_contrat(id).await
    }

    async fn read_all(&self) -> Result<Vec<Contract>, DomainError> {
        self.contrat_persistence_provider.find_all().await
    }

    async fn update(&self, contrat: Contract) -> Result<Contract, DomainError> {
        let existant = self.trouver_contrat(contrat.get_id()).await?;
        if *existant.get_status() != StatutContrat::EnAttente {
            return Err(DomainError::ContratNonModifiableError(
                "Seul un contrat EN_ATTENTE peut être modifié".to_string(),
                contrat.get_id().clone(),
            ));
        }

        let aujourdhui = self.clock.now_local();
        let client = self.trouver_client(contrat.get_client_id()).await?;
        let vehicule = self.trouver_vehicule(contrat.get_vehicule_id()).await?;
        let contrat_modifie = existant.modifier_details(
            client.get_id().clone(),
            vehicule.get_immatriculation().clone(),
            *contrat.get_date_debut(),
            *contrat.get_date_fin(),
        )?;
        self.valider_reservation(&contrat_modifie, &client, &vehicule, &aujourdhui)
            .await?;

        self.contrat_persistence_provider
            .save(contrat_modifie)
            .await
    }

    async fn delete(&self, id: ContractId) -> Result<(), DomainError> {
        let contrat = self.trouver_contrat(&id).await?;
        if [StatutContrat::EnCours, StatutContrat::EnRetard].contains(contrat.get_status()) {
            return Err(DomainError::ContratNonModifiableError(
                "Un contrat EN_COURS ou EN_RETARD ne peut pas être supprimé".to_string(),
                contrat.get_id().clone(),
            ));
        }
        self.contrat_persistence_provider.delete_by_id(id).await
    }

    async fn start(&self, id: ContractId) -> Result<Contract, DomainError> {
        let mut contrat = self.trouver_contrat(&id).await?;
        let mut vehicule = self.trouver_vehicule(contrat.get_vehicule_id()).await?;
        if *contrat.get_status() != StatutContrat::EnAttente {
            return Err(DomainError::ContratNonModifiableError(
                "Seul un contrat EN_ATTENTE peut être démarré".to_string(),
                contrat.get_id().clone(),
            ));
        }
        let aujourdhui = self.clock.now_local();
        if aujourdhui < *contrat.get_date_debut() {
            return Err(DomainError::ContratNonModifiableError(
                "Un contrat ne peut pas démarrer avant sa date de début".to_string(),
                contrat.get_id().clone(),
            ));
        }
        if aujourdhui > *contrat.get_date_fin() {
            return Err(DomainError::ContratNonModifiableError(
                "Un contrat ne peut pas démarrer après sa date de fin".to_string(),
                contrat.get_id().clone(),
            ));
        }
        if *vehicule.get_status() == StatutVehicule::EnPanne {
            return Err(DomainError::VehiculeEnPanneError(
                vehicule.get_immatriculation().clone(),
            ));
        }
        if *vehicule.get_status() == StatutVehicule::EnLocation {
            return Err(DomainError::VehiculeEnLocationError(
                vehicule.get_immatriculation().clone(),
            ));
        }
        contrat.demarrer()?;
        vehicule.demarer_location()?;
        let contrat_enregistre = self.contrat_persistence_provider.save(contrat).await?;
        self.vehicule_persitence_provider.save(vehicule).await?;
        Ok(contrat_enregistre)
    }

    async fn finish(&self, id: ContractId) -> Result<Contract, DomainError> {
        let mut contrat = self.trouver_contrat(&id).await?;
        let mut vehicule = self.trouver_vehicule(contrat.get_vehicule_id()).await?;

        if [StatutContrat::EnCours, StatutContrat::EnRetard].contains(contrat.get_status()) {
            return Err(DomainError::ContratNonModifiableError(
                "Seul un contrat EN_COURS ou EN_RETARD peut être terminé".to_string(),
                contrat.get_id().clone(),
            ));
        }
        contrat.terminer()?;
        if *vehicule.get_status() == StatutVehicule::EnLocation {
            vehicule.terminer_location()?;
        }
        let contrat_enregistre = self.contrat_persistence_provider.save(contrat).await?;
        self.vehicule_persitence_provider.save(vehicule).await?;
        Ok(contrat_enregistre)
    }

    async fn cancel(&self, id: ContractId) -> Result<Contract, DomainError> {
        let mut contrat = self.trouver_contrat(&id).await?;
        contrat.annuler()?;
        self.contrat_persistence_provider.save(contrat).await
    }

    async fn mark_late_contracts(&self) -> Result<Vec<Contract>, DomainError> {
        let aujourdhui = self.clock.now_local();
        let contrats_mis_en_retard: Vec<Contract> = self
            .contrat_persistence_provider
            .find_by_status(StatutContrat::EnCours)
            .await?
            .into_iter()
            .filter(|contrat| aujourdhui > *contrat.get_date_fin())
            .collect();

        let mut contrats_enregistres = Vec::with_capacity(contrats_mis_en_retard.len());
        for mut contrat in contrats_mis_en_retard {
            contrat.marquer_en_retard(aujourdhui);
            contrats_enregistres.push(self.contrat_persistence_provider.save(contrat).await?);
        }
        Ok(contrats_enregistres)
    }

    async fn cancel_contracts_with_unreturned_vehicle(&self) -> Result<Vec<Contract>, DomainError> {
        let aujourdhui = self.clock.now_local();
        let contrats_en_retard: Vec<Contract> = self
            .contrat_persistence_provider
            .find_by_status(StatutContrat::EnRetard)
            .await?
            .into_iter()
            .filter(|contrat| {
                aujourdhui
                    > contrat.get_date_fin().clone()
                        + Span::new().days(DELAI_TOLERE_AVANT_ANNULATION_JOURS as i64)
            })
            .collect();

        let contrats_a_bloquer: Vec<Contract> = self
            .contrat_persistence_provider
            .find_by_status(StatutContrat::EnAttente)
            .await?
            .into_iter()
            .filter(|contrat| !(*contrat.get_date_debut() > aujourdhui))
            .filter(|contrat| {
                contrats_en_retard.iter().any(|en_retard| {
                    *en_retard.get_vehicule_id() == *contrat.get_vehicule_id()
                        && *en_retard.get_date_fin() < *contrat.get_date_debut()
                })
            })
            .collect();

        let mut contrats_annules: Vec<Contract> = Vec::with_capacity(contrats_a_bloquer.len());
        for mut contrat in contrats_a_bloquer {
            contrat.annuler()?;
            contrats_annules.push(self.contrat_persistence_provider.save(contrat).await?);
        }
        Ok(contrats_annules)
    }

    async fn cancel_expired_pending_contracts(&self) -> Result<Vec<Contract>, DomainError> {
        let aujourdhui = self.clock.now_local();
        self.annuler(
            self.contrat_persistence_provider
                .find_by_status(StatutContrat::EnAttente)
                .await?
                .into_iter()
                .filter(|contrat| *contrat.get_date_fin() < aujourdhui)
                .collect(),
        )
        .await
    }

    async fn cancel_pending_contracts_of_damaged_vehicle(
        &self,
        immatriculation: Immatriculation,
    ) -> Result<Vec<Contract>, DomainError> {
        let vehicule = self.trouver_vehicule(&immatriculation).await?;
        if *vehicule.get_status() != StatutVehicule::EnPanne {
            return Ok(Vec::new());
        }
        self.annuler(
            self.contrat_persistence_provider
                .find_by_vehicle_id(&immatriculation)
                .await?
                .into_iter()
                .filter(|contrat| *contrat.get_status() == StatutContrat::EnAttente)
                .collect(),
        )
        .await
    }

    /* if (map.get(key) == null) {
        V newValue = mappingFunction.apply(key);
        if (newValue != null)
            map.put(key, newValue);
    }*/
    async fn cancel_pending_contracts_of_damaged_vehicles(
        &self,
    ) -> Result<Vec<Contract>, DomainError> {
        let contrats_en_attente = self
            .contrat_persistence_provider
            .find_by_status(StatutContrat::EnAttente)
            .await?;

        let mut vehicule_en_panne: HashMap<Immatriculation, bool> = HashMap::new();
        let mut contrats_a_bloquer: Vec<Contract> = Vec::new();

        for contrat in contrats_en_attente {
            let id = contrat.get_vehicule_id();
            let en_panne = match vehicule_en_panne.entry(id.clone()) {
                Entry::Occupied(entry) => *entry.get(),
                Entry::Vacant(entry) => *entry.insert(self.est_en_panne(id).await?),
            };
            if en_panne {
                contrats_a_bloquer.push(contrat);
            }
        }
        self.annuler(contrats_a_bloquer).await
    }
}

impl ContratService {
    async fn est_en_panne(&self, immatriculation: &Immatriculation) -> Result<bool, DomainError> {
        Ok(
            match self
                .vehicule_persitence_provider
                .find_by_immatriculation(&immatriculation)
                .await?
            {
                Some(vehicule) => *vehicule.get_status() == StatutVehicule::EnPanne,
                None => false,
            },
        )
    }

    async fn annuler(&self, contrats: Vec<Contract>) -> Result<Vec<Contract>, DomainError> {
        let mut contrats_annules = Vec::with_capacity(contrats.len());
        for mut contrat in contrats {
            contrat.annuler()?;
            contrats_annules.push(self.contrat_persistence_provider.save(contrat).await?);
        }
        Ok(contrats_annules)
    }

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
        self.contrat_validator
            .valider_reservation(DemandeReservation::new(
                contrat,
                client,
                vehicule,
                contrats_du_vehicule.iter().collect(),
                aujourdhui,
            )?)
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
