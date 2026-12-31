use std::{error::Error, sync};

use jiff::civil::DateTime;

use crate::model::{
    client::Client,
    new_type::{
        client_id::ClientId, contract_id::ContractId, immatriculation::Immatriculation,
        num_permis::NumPermis,
    },
};

#[derive(Debug, thiserror::Error)]
pub enum DomainError {
    #[error("Argument invalide : [{0}]")]
    IllegalArgumentError(String),

    #[error("Un client avec cette identité existe déjà : [{0}]")]
    ClientDejaExistantError(ClientId),

    #[error("Le numéro de permis exite déjà en base de données : [{0}]")]
    PermisDejaUtiliseError(NumPermis),

    #[error("La date est dans le futur : [{0}]")]
    DateDeNaissanceFutureError(DateTime),

    #[error("Le client possède des contrats actifs : [{0}]")]
    ClientAvecContratsActifs(ClientId),

    #[error("Ressource introuvable")]
    RessourceIntrouvableError,

    #[error("Erreur de persistance : [{0}]")]
    PersistenceError(Box<dyn Error + Send + Sync>),

    #[error("Erreur temporelle : [{0}]")]
    TimeError(Box<dyn Error + Send + Sync>),

    #[error("Erreur de conversion : [{0}]")]
    ConversionError(Box<dyn Error + Send + Sync>),

    #[error("Véhicule en panne : [{0}]")]
    VehiculeEnPanneError(Immatriculation),

    #[error("Véhicule déjà loué : [{0}]")]
    VehiculeDejaLoueError(Immatriculation),

    #[error("Le véhicule n'est pas actuellement en location : [{0}]")]
    VehiculePasEnLocationError(Immatriculation),

    #[error("Le véhicule est actuellement en location : [{0}]")]
    VehiculeEnLocationError(Immatriculation),

    #[error("Le véhicule existe déjà : [{0}]")]
    VehiculeDejaExistantError(Immatriculation),

    #[error("Des contrats sont associés au véhicule : [{0}]")]
    VehiculeAvecContratsActifsError(Immatriculation),

    #[error("Le client doit être majeur pour réserver un véhicule : [{0}]")]
    ClientMineurError(ClientId),

    #[error("{0} : [{1}]")]
    ContratNonModifiableError(String, ContractId),

    #[error("Une location active existe déjà pour ce véhicule sur cette période : [{0}]")]
    ChevauchementLocationError(Immatriculation),
}
