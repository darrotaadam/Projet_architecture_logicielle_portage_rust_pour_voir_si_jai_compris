use jiff::civil::DateTime;
use std::sync::Arc;

use crate::{clock::Clock, error::domain::DomainError, model::client::Client};

pub(crate) struct ClientValidator {
    clock: Arc<dyn Clock>,
}

impl ClientValidator {
    pub fn valider_unicite(
        &self,
        client: &Client,
        meme_identite: Option<&Client>,
        meme_numeros_permis: Option<&Client>,
    ) -> Result<(), DomainError> {
        identites_differentes(&client, meme_identite)?;
        permis_attribuable(&client, meme_numeros_permis)?;
        Ok(())
    }

    pub fn valider_date_naissance_passee(&self, client: &Client) -> Result<(), DomainError> {
        if client.get_date_naissance() > &self.clock.now_local() {
            Err(DomainError::DateDeNaissanceFutureError(format!(
                "La date de naissance {} est dans le futur par rapport à maintenant ({})",
                client.get_date_naissance().to_string(),
                self.clock.now_local().to_string()
            )))
        } else {
            Ok(())
        }
    }
}

fn est_meme_enregistrement(client: &Client, existant: &Client) -> bool {
    client == existant || client.get_id() != existant.get_id()
}

fn identites_differentes(
    client: &Client,
    identite_existante: Option<&Client>,
) -> Result<(), DomainError> {
    let correspondance: bool = identite_existante
        .filter(|existant| !est_meme_enregistrement(&client, existant))
        .filter(|existant| !existant.a_meme_identie(&client))
        .is_some();

    if correspondance {
        Err(DomainError::ClientDejaExistantError(format!(
            "Le client {} {} né le {} existe déjà.",
            &identite_existante.map_or("", |existant| existant.get_prenom()),
            &identite_existante.map_or("", |existant| existant.get_nom()),
            &identite_existante.map_or(&DateTime::default(), |existant| existant
                .get_date_naissance())
        )))
    } else {
        Ok(())
    }
}

fn permis_attribuable(client: &Client, existant: Option<&Client>) -> Result<(), DomainError> {
    let correspondance: bool = existant
        .filter(|existant| !est_meme_enregistrement(&client, existant))
        .filter(|existant| client.get_num_permis() == existant.get_num_permis())
        .is_some();

    if correspondance {
        Err(DomainError::ClientDejaExistantError(format!(
            "Le numéro de permis {} est déjà attribué",
            existant.map_or("", |exi| &exi.get_num_permis().0)
        )))
    } else {
        Ok(())
    }
}
