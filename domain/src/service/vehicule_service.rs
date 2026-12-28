use crate::error::domain::DomainError;
use crate::event::vehicule_en_panne_event::VehiculeEnPanneEvent;
use crate::model::new_type::contract_status::StatutContrat;
use crate::model::{
    new_type::immatriculation::Immatriculation, new_type::vehicle_status::StatutVehicule,
    vehicule::Vehicule,
};
use crate::ports::r#in::vehicule_use_case::VehiculeUseCase;
use crate::ports::out::{
    contract_persistence_provider::ContractPersistenceProvider,
    vehicule_event_publisher::VehiculeEventPublisher,
    vehicule_persistence_provider::VehiculePersistenceProvider,
};
use crate::validation::vehicule_validator::VehiculeValidator;
use crate::{clock::Clock, service::STATUTS_CONTRAT_ACTIFS};
use std::process::exit;
use std::sync::Arc;

pub(crate) struct VehiculeService {
    persistence_provider: Arc<dyn VehiculePersistenceProvider>,
    contract_persistence_provider: Arc<dyn ContractPersistenceProvider>,
    event_publisher: Arc<dyn VehiculeEventPublisher>,
    validator: Arc<VehiculeValidator>,
    clock: Arc<dyn Clock>,
}

impl VehiculeService {
    pub fn new(
        persistence_provider: Arc<dyn VehiculePersistenceProvider>,
        contract_persistence_provider: Arc<dyn ContractPersistenceProvider>,
        event_publisher: Arc<dyn VehiculeEventPublisher>,
        validator: Arc<VehiculeValidator>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            persistence_provider,
            contract_persistence_provider,
            event_publisher,
            validator,
            clock,
        }
    }
}

#[async_trait::async_trait]
impl VehiculeUseCase for VehiculeService {
    async fn create(&self, vehicule: Vehicule) -> Result<Vehicule, DomainError> {
        if vehicule.get_status() == &StatutVehicule::EnLocation {
            return Err(DomainError::VehiculeEnLocationError(
                vehicule.get_immatriculation().clone(),
            ));
        }
        self.validator
            .valider_date_acquisition(vehicule.get_date_acquisition())?;
        self.validator.valider_unicite_immatriculation(
            &vehicule,
            self.persistence_provider
                .find_by_immatriculation(vehicule.get_immatriculation())
                .await?
                .as_ref(),
        )?;
        Ok(self.persistence_provider.create(vehicule).await?)
    }

    async fn read(&self, immatriculation: &Immatriculation) -> Result<Vehicule, DomainError> {
        let found: Option<Vehicule> = self
            .persistence_provider
            .find_by_immatriculation(&immatriculation)
            .await?;

        found.ok_or_else(|| DomainError::RessourceIntrouvableError)
    }

    async fn read_all(&self) -> Result<Vec<Vehicule>, DomainError> {
        self.persistence_provider.find_all().await
    }

    async fn update(&self, vehicule: Vehicule) -> Result<Vehicule, DomainError> {
        let mut existant = self.read(vehicule.get_immatriculation()).await?;
        self.validator
            .valider_date_acquisition(vehicule.get_date_acquisition())?;
        existant.modifier_caracteristiques(
            vehicule.get_marque().clone(),
            vehicule.get_modele().clone(),
            vehicule.get_motorisation().clone(),
            vehicule.get_couleur().clone(),
            *vehicule.get_date_acquisition(),
        );
        Ok(self.persistence_provider.save(existant).await?)
    }

    async fn delete(&self, immatriculation: Immatriculation) -> Result<(), DomainError> {
        let vehicule = self.read(&immatriculation).await?;
        if vehicule.get_status() == &StatutVehicule::EnLocation {
            return Err(DomainError::VehiculeEnLocationError(immatriculation));
        }
        match self
            .contract_persistence_provider
            .find_by_vehicle_id(&immatriculation)
            .await?
            .iter()
            .filter(|contract| STATUTS_CONTRAT_ACTIFS.contains(contract.get_status()))
            .next()
        {
            Some(contrat_actif) => Err(DomainError::VehiculeAvecContratsActifsError(
                contrat_actif.get_vehicule_id().clone(),
            )),
            None => Ok(self
                .persistence_provider
                .delete_by_immatriculation(immatriculation)
                .await?),
        }
    }

    async fn declare_damaged(
        &self,
        immatriculation: Immatriculation,
    ) -> Result<Vehicule, DomainError> {
        let mut vehicule = self.read(&immatriculation).await?;
        let status_precedent = vehicule.get_status().clone();

        if status_precedent == StatutVehicule::EnPanne {
            return Ok(vehicule);
        }

        vehicule.declarer_en_panne();
        let vehicule_en_panne = self.persistence_provider.save(vehicule).await?;
        self.event_publisher
            .publish(VehiculeEnPanneEvent::new(
                immatriculation,
                status_precedent.clone(),
                self.clock.now_local(),
            ))
            .await?;
        Ok(vehicule_en_panne)
    }

    async fn declare_repaired(
        &self,
        immatriculation: Immatriculation,
    ) -> Result<Vehicule, DomainError> {
        let mut vehicule = self.read(&immatriculation).await?;
        let contrat_en_cours: bool = self
            .contract_persistence_provider
            .find_by_vehicle_id(&immatriculation)
            .await?
            .iter()
            .any(|contract| {
                [StatutContrat::EnCours, StatutContrat::EnRetard].contains(contract.get_status())
            });
        vehicule.remettre_disponible();
        if contrat_en_cours {
            vehicule.demarer_location();
        }

        Ok(self.persistence_provider.save(vehicule).await?)
    }
}
