use jiff::civil::DateTime;

use crate::model::{
    client::Client,
    new_type::{client_id::ClientId, num_permis::NumPermis},
};

pub trait ClientPersistenceProvider {
    fn save(client: Client) -> Client;
    fn find_by_id(id: ClientId) -> Option<Client>;
    fn find_all() -> Vec<Client>;
    fn find_by_identity(nom: String, prenom: String, date_naissance: DateTime) -> Option<Client>;
    fn find_by_num_permis(num_permis: NumPermis) -> Option<Client>;
    fn delete(client: Client);
}
