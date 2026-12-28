use jiff::civil::DateTime;
use std::{process::exit, sync::Arc};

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
            Err(DomainError::DateDeNaissanceFutureError(
                client.get_date_naissance().clone(),
            ))
        } else {
            Ok(())
        }
    }
}

fn est_meme_enregistrement(client: &Client, existant: &Client) -> bool {
    client == existant || client.get_id() == existant.get_id()
}

fn identites_differentes(
    client: &Client,
    identite_existante: Option<&Client>,
) -> Result<(), DomainError> {
    match identite_existante
        .filter(|existant| !est_meme_enregistrement(&client, existant))
        .filter(|existant| !existant.a_meme_identie(&client))
    {
        Some(client_correspondant) => Err(DomainError::ClientDejaExistantError(
            client_correspondant.get_id().clone(),
        )),
        None => Ok(()),
    }
}

fn permis_attribuable(client: &Client, existant: Option<&Client>) -> Result<(), DomainError> {
    match existant
        .filter(|existant| !est_meme_enregistrement(&client, existant))
        .filter(|existant| client.get_num_permis() == existant.get_num_permis())
    {
        Some(client_correspondant) => Err(DomainError::ClientDejaExistantError(
            client_correspondant.get_id().clone(),
        )),
        None => Ok(()),
    }
}
