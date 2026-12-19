use crate::{
    error::domain::DomainError,
    model::{client::Client, new_type::client_id::ClientId},
};

pub trait ClientUseCase {
    fn create(&self, client: Client) -> Result<Client, DomainError>;
    fn read(&self, client_id: ClientId) -> Result<Client, DomainError>;
    fn read_all(&self) -> Result<Vec<Client>, DomainError>;
    fn update(&self, client: Client) -> Result<Client, DomainError>;
    fn delete(&self, client_id: ClientId) -> Result<(), DomainError>;
}
