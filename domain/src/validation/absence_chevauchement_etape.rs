use jiff::civil::DateTime;

use crate::{
    error::domain::DomainError,
    model::{contract::Contract, new_type::contract_status::StatutContrat},
    validation::{
        contrat_validator::est_meme_enregistrement, demande_reservation::DemandeReservation,
        etape_validation::EtapeValidation,
    },
};

pub struct AbsenceChevauchementEtape {}

impl<'a> EtapeValidation<DemandeReservation<'a>> for AbsenceChevauchementEtape {
    fn verifier(&self, demande: &DemandeReservation) -> Result<(), DomainError> {
        let contrat: &Contract = demande.contrat();
        if !contrat.bloque_le_vehicule() {
            return Ok(());
        }
        for existant in demande.contrats_du_vehicule() {
            if est_meme_enregistrement(contrat, existant)
                || !existant.bloque_le_vehicule()
                || *contrat.get_vehicule_id() != *existant.get_vehicule_id()
            {
                continue;
            }
            if contrat.chevauche(
                existant.get_date_debut(),
                &fin_occupation(existant, demande.aujourdhui()),
            )? {
                return Err(DomainError::ChevauchementLocationError(
                    demande.vehicule().get_immatriculation().clone(),
                ));
            }
        }

        Ok(())
    }
}

fn fin_occupation(existant: &Contract, aujourdhui: &DateTime) -> DateTime {
    match *existant.get_status() == StatutContrat::EnRetard
        && *aujourdhui > *existant.get_date_fin()
    {
        true => aujourdhui.clone(),
        false => existant.get_date_fin().clone(),
    }
}
