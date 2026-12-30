use uuid::Uuid;

use crate::clock::Clock;
use crate::error::domain::DomainError;
use crate::model::new_type::contract_status::StatutContrat;
use crate::model::{client::Client, contract::Contract, new_type::client_id::ClientId};
use crate::ports::r#in::client_usecase::ClientUseCase;
use crate::ports::out::{
    client_persistence_provider::ClientPersistenceProvider,
    contract_persistence_provider::ContractPersistenceProvider,
};
use crate::service::STATUTS_CONTRAT_ACTIFS;
use crate::validation::client_validator::ClientValidator;
use std::sync::Arc;

pub(crate) struct ClientService {
    persistence_provider: Arc<dyn ClientPersistenceProvider>,
    contract_persistence_provider: Arc<dyn ContractPersistenceProvider>,
    clock: Arc<dyn Clock>,
    validator: Arc<ClientValidator>,
}

impl ClientService {
    pub fn new(
        persistence_provider: Arc<dyn ClientPersistenceProvider>,
        contract_persistence_provider: Arc<dyn ContractPersistenceProvider>,
        clock: Arc<dyn Clock>,
        validator: Arc<ClientValidator>,
    ) -> Self {
        Self {
            persistence_provider,
            contract_persistence_provider,
            clock,
            validator,
        }
    }
}

#[async_trait::async_trait]
impl ClientUseCase for ClientService {
    async fn create(&self, client: Client) -> Result<Client, DomainError> {
        self.validator.valider_date_naissance_passee(&client)?;
        let nouveau_client: Client = Client::new(
            ClientId(Uuid::now_v7()),
            client.prenom().clone(),
            client.nom().clone(),
            client.date_naissance().clone(),
            client.num_permis().clone(),
            client.adresse().clone(),
        );

        self.validator.valider_unicite(
            &nouveau_client,
            self.persistence_provider
                .find_by_identity(
                    nouveau_client.nom(),
                    nouveau_client.prenom(),
                    nouveau_client.date_naissance(),
                )
                .await?
                .as_ref(),
            self.persistence_provider
                .find_by_num_permis(nouveau_client.num_permis())
                .await?
                .as_ref(),
        )?;
        Ok(self.persistence_provider.save(nouveau_client).await?)
    }

    async fn read(&self, client_id: &ClientId) -> Result<Client, DomainError> {
        self.persistence_provider
            .find_by_id(&client_id)
            .await?
            .ok_or_else(|| DomainError::RessourceIntrouvableError)
    }

    async fn read_all(&self) -> Result<Vec<Client>, DomainError> {
        Ok(self.persistence_provider.find_all().await?)
    }

    async fn update(&self, client: Client) -> Result<Client, DomainError> {
        self.read(&client.id()).await?;
        self.validator.valider_date_naissance_passee(&client)?;
        self.validator.valider_unicite(
            &client,
            self.persistence_provider
                .find_by_identity(client.nom(), client.prenom(), client.date_naissance())
                .await?
                .as_ref(),
            self.persistence_provider
                .find_by_num_permis(client.num_permis())
                .await?
                .as_ref(),
        )?;
        Ok(self.persistence_provider.save(client).await?)
    }

    async fn delete(&self, client_id: ClientId) -> Result<(), DomainError> {
        let client = self.read(&client_id).await?;
        let contrats_client: Vec<Contract> = self
            .contract_persistence_provider
            .find_by_client_id(&client_id)
            .await?;

        let contrat_actifs: Vec<&Contract> = contrats_client
            .iter()
            .filter(|contract| STATUTS_CONTRAT_ACTIFS.contains(contract.get_status()))
            .collect();

        if contrat_actifs.len() > 0 {
            return Err(DomainError::ClientAvecContratsActifs(client.id().clone()));
        }
        self.persistence_provider.delete_by_id(client_id).await?;
        Ok(())
    }
}
