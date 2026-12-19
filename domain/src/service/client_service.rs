use uuid::Uuid;

use crate::clock::Clock;
use crate::error::domain::DomainError;
use crate::model::contract_status::ContractStatus;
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
    validator: ClientValidator,
}

impl ClientService {
    pub fn new(
        persistence_provider: Arc<dyn ClientPersistenceProvider>,
        contract_persistence_provider: Arc<dyn ContractPersistenceProvider>,
        clock: Arc<dyn Clock>,
        validator: ClientValidator,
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
            client.get_prenom().clone(),
            client.get_nom().clone(),
            client.get_date_naissance().clone(),
            client.get_num_permis().clone(),
            client.get_adresse().clone(),
        );

        self.validator.valider_unicite(
            &nouveau_client,
            self.persistence_provider
                .find_by_identity(
                    nouveau_client.get_nom(),
                    nouveau_client.get_prenom(),
                    nouveau_client.get_date_naissance(),
                )
                .await?
                .as_ref(),
            self.persistence_provider
                .find_by_num_permis(nouveau_client.get_num_permis())
                .await?
                .as_ref(),
        )?;
        Ok(self.persistence_provider.save(nouveau_client).await?)
    }

    async fn read(&self, client_id: ClientId) -> Result<Client, DomainError> {
        self.persistence_provider
            .find_by_id(&client_id)
            .await?
            .ok_or_else(|| {
                DomainError::RessourceIntrouvableError(format!(
                    "Client introuvable : {}",
                    client_id
                ))
            })
    }

    async fn read_all(&self) -> Result<Vec<Client>, DomainError> {
        Ok(self.persistence_provider.find_all().await?)
    }

    async fn update(&self, client: Client) -> Result<Client, DomainError> {
        self.read(client.get_id().clone()).await?;
        self.validator.valider_date_naissance_passee(&client)?;
        self.validator.valider_unicite(
            &client,
            self.persistence_provider
                .find_by_identity(
                    client.get_nom(),
                    client.get_prenom(),
                    client.get_date_naissance(),
                )
                .await?
                .as_ref(),
            self.persistence_provider
                .find_by_num_permis(client.get_num_permis())
                .await?
                .as_ref(),
        )?;
        Ok(self.persistence_provider.save(client).await?)
    }

    async fn delete(&self, client_id: ClientId) -> Result<(), DomainError> {
        let client = self.read(client_id.clone()).await?;
        let contrats_client: Vec<Contract> = self
            .contract_persistence_provider
            .find_by_client_id(&client_id)
            .await?;

        let contrat_actifs: Vec<&Contract> = contrats_client
            .iter()
            .filter(|contract| STATUTS_CONTRAT_ACTIFS.contains(contract.get_status()))
            .collect();

        if contrat_actifs.len() > 0 {
            return Err(DomainError::ClientAvecContratsActifs(format!(
                "Le client id:{:#?} possède {} contrats actifs",
                client.get_id(),
                contrat_actifs.len()
            )));
        }
        self.persistence_provider.delete_by_id(client_id).await?;
        Ok(())
    }
}
