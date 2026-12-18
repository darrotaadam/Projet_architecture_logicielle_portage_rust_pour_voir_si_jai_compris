use uuid::Uuid;

use crate::clock::Clock;
use crate::error::domain::DomainError;
use crate::model::{client::Client, new_type::client_id::ClientId};
use crate::ports::r#in::client_usecase::ClientUseCase;
use crate::ports::out::client_persistence_provider::ClientPersistenceProvider;
use crate::validation::client_validator::ClientValidator;
use std::sync::Arc;

pub(crate) struct ClientService {
    persistence_provider: Arc<dyn ClientPersistenceProvider>,
    contract_persistence_provider: Arc<dyn ContractPersistenceProvider>,
    clock: Arc<dyn Clock>,
    validator: ClientValidator,
}

impl ClientUseCase for ClientService {
    fn create(&self, client: Client) -> Result<Client, DomainError> {
        self.validator.valider_date_naissance_passee(&client)?;
        let nouveau_client: Client = Client::new(
            ClientId(Uuid::now_v7()),
            client.get_prenom().clone(),
            client.get_nom().clone(),
            *client.get_date_naissance(),
            *client.get_num_permis().to_owned(),
            client.get_adresse().clone(),
        );

        self.validator.valider_unicite(
            nouveau_client,
            self.persistence_provider.find_by_identity(
                nouveau_client.get_nom(),
                nouveau_client.get_prenom(),
                nouveau_client.get_date_naissance(),
            ),
            self.persistence_provider
                .find_by_num_permis(nouveau_client.get_num_permis()),
        )?;
        self.persistence_provider.save(nouveau_client)?
    }
}
