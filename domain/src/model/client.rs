use crate::model::new_type::num_permis::NumPermis;
use crate::validation::not_empty_argument::not_empty;
use crate::{error::illegal_argument::IllegalArgumentError, model::new_type::client_id::ClientId};
use jiff::civil::DateTime;

pub struct Client {
    id: ClientId,
    prenom: String,
    nom: String,
    date_naissance: DateTime,
    num_permis: NumPermis,
    adresse: String,
}

// getters
impl Client {
    fn get_id(&self) -> &ClientId {
        &self.id
    }
    fn get_prenom(&self) -> &String {
        &self.prenom
    }
    fn get_nom(&self) -> &String {
        &self.nom
    }
    fn get_date_naissance(&self) -> &DateTime {
        &self.date_naissance
    }
    fn get_num_permis(&self) -> &NumPermis {
        &self.num_permis
    }
    fn get_adresse(&self) -> &String {
        &self.adresse
    }
}

// setters
impl Client {
    fn set_prenom(&mut self, nouveau_prenom: String) -> Result<&Self, IllegalArgumentError> {
        self.prenom = not_empty(nouveau_prenom)?;
        Ok(self)
    }
}

impl PartialEq<Client> for Client {
    fn eq(&self, other: &Client) -> bool {
        self == other || self.id == other.id
    }
}
