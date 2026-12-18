use crate::model::{client::Client, new_type::client_id::ClientId};

pub trait ClientUseCase {
    fn create(client: Client) -> Client;
    fn read(client_id: ClientId) -> Client;
    fn read_all() -> Vec<Client>;
    fn update(client: Client) -> Client;
    fn delete(client_id: ClientId);
}
