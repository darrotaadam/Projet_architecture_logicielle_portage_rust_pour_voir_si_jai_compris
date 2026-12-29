use jiff::civil::DateTime;

use crate::{
    error::domain::DomainError,
    model::{
        client::Client,
        new_type::{client_id::ClientId, num_permis::NumPermis},
    },
};
#[async_trait::async_trait]
pub trait ClientPersistenceProvider: Send + Sync {
    /** Enregistre un nouveau client ou persiste ses modifications. */
    async fn save(&self, client: Client) -> Result<Client, DomainError>;
    async fn find_by_id(&self, id: &ClientId) -> Result<Option<Client>, DomainError>;
    async fn find_all(&self) -> Result<Vec<Client>, DomainError>;
    async fn find_by_identity(
        &self,
        nom: &String,
        prenom: &String,
        date_naissance: &DateTime,
    ) -> Result<Option<Client>, DomainError>;
    async fn find_by_num_permis(
        &self,
        num_permis: &NumPermis,
    ) -> Result<Option<Client>, DomainError>;
    async fn delete_by_id(&self, client: ClientId) -> Result<(), DomainError>;
}
