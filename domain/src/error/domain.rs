use std::error::Error;

#[derive(Debug, thiserror::Error)]
pub enum DomainError {
    #[error("Argument invalide : [{0}]")]
    IllegalArgumentError(String),

    #[error("Un client avec cette identité existe déjà : [{0}]")]
    ClientDejaExistantError(String),

    #[error("Le numéro de permis exite déjà en base de données : [{0}]")]
    PermisDejaUtiliseError(String),

    #[error("La date est dans le futur : [{0}]")]
    DateDeNaissanceFutureError(String),

    #[error("Le client possède des contrats actifs : [{0}]")]
    ClientAvecContratsActifs(String),

    #[error("Ressource introuvable : [{0}]")]
    RessourceIntrouvableError(String),

    #[error("Erreur de persistance : {0}")]
    PersistenceError(Box<dyn Error + Send + Sync>),

    #[error("Véhicule en panne : [{0}]")]
    VehiculeEnPanneError(String),

    #[error("Véhicule déjà loué : [{0}]")]
    VehiculeDejaLoueError(String),

    #[error("Le véhicule n'est pas actuellement en location : [{0}]")]
    VehiculePasEnLocationError(String),

    #[error("Le véhicule est actuellement en location : [{0}]")]
    VehiculeEnLocationError(String),

    #[error("Le véhicule existe déjà : [{0}]")]
    VehiculeDejaExistantError(String),
}
