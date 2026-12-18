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
}
