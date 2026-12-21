use crate::{
    error::domain::DomainError,
    model::{client::Client, new_type::client_id::ClientId},
};

#[async_trait::async_trait]
pub trait ClientUseCase: Send + Sync {
    async fn create(&self, client: Client) -> Result<Client, DomainError>;
    async fn read(&self, client_id: &ClientId) -> Result<Client, DomainError>;
    async fn read_all(&self) -> Result<Vec<Client>, DomainError>;
    async fn update(&self, client: Client) -> Result<Client, DomainError>;
    async fn delete(&self, client_id: ClientId) -> Result<(), DomainError>;
}
