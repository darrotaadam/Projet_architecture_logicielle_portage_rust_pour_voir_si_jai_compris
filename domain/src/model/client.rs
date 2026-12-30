use crate::model::new_type::num_permis::NumPermis;
use crate::validation::not_empty_argument::not_empty;
use crate::{error::illegal_argument::IllegalArgumentError, model::new_type::client_id::ClientId};
use getset::Getters;
use jiff::civil::DateTime;

#[derive(Debug, Clone, Getters)]
#[getset(get = "pub")]
pub struct Client {
    id: ClientId,
    prenom: String,
    nom: String,
    date_naissance: DateTime,
    num_permis: NumPermis,
    adresse: String,
}

impl Client {
    pub fn new(
        id: ClientId,
        prenom: String,
        nom: String,
        date_naissance: DateTime,
        num_permis: NumPermis,
        adresse: String,
    ) -> Client {
        Self {
            id,
            prenom,
            nom,
            date_naissance,
            num_permis,
            adresse,
        }
    }
}

impl Client {
    pub fn a_meme_identie(&self, autre: &Client) -> bool {
        self.nom().eq_ignore_ascii_case(autre.nom())
            && self.prenom().eq_ignore_ascii_case(autre.prenom())
            && self.date_naissance() == autre.date_naissance()
    }
}

// setters
impl Client {
    pub fn set_prenom(&mut self, nouveau_prenom: String) -> Result<&Self, IllegalArgumentError> {
        self.prenom = not_empty(nouveau_prenom, "Le prénom est obligatoire")?;
        Ok(self)
    }
    pub fn set_nom(&mut self, nouveau_nom: String) -> Result<&Self, IllegalArgumentError> {
        self.nom = not_empty(nouveau_nom, "Le nom est obligatoire")?;
        Ok(self)
    }
    pub fn set_date_naissance(&mut self, nouvelle_date: DateTime) -> &Self {
        self.date_naissance = nouvelle_date;
        self
    }
    pub fn set_num_permis(&mut self, num_permis: NumPermis) -> &Self {
        self.num_permis = num_permis;
        self
    }
    pub fn set_adresse(&mut self, adresse: String) -> &Self {
        self.adresse = adresse;
        self
    }
}

impl PartialEq<Client> for Client {
    fn eq(&self, other: &Client) -> bool {
        self == other || self.id == other.id
    }
}

impl std::fmt::Display for Client {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({:#?})", self)
    }
}
