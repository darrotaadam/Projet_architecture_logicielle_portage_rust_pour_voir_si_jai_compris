use jiff::civil::DateTime;

use crate::{
    error::domain::DomainError,
    model::{
        client::Client,
        new_type::{client_id::ClientId, num_permis::NumPermis},
    },
};

pub trait ClientPersistenceProvider {
    fn save(&self, client: Client) -> Result<Client, DomainError>;
    fn find_by_id(&self, id: &ClientId) -> Result<Option<Client>, DomainError>;
    fn find_all(&self) -> Result<Vec<Client>, DomainError>;
    fn find_by_identity(
        &self,
        nom: &String,
        prenom: &String,
        date_naissance: &DateTime,
    ) -> Result<Option<Client>, DomainError>;
    fn find_by_num_permis(&self, num_permis: &NumPermis) -> Result<Option<Client>, DomainError>;
    fn delete_by_id(&self, client: ClientId) -> Result<(), DomainError>;
}
