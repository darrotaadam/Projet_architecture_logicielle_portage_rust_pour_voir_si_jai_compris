#[derive(Debug, thiserror::Error)]
pub enum DomainError {
    #[error("Argument invalide : [{0}]")]
    IllegalArgumentError(String),

    #[error("Un client avec cette identité existe déjà")]
    ClientDejaExistantError(String),

    #[error("Le numéro de permis exite déjà en base de données : [{0}]")]
    PermisDejaUtiliseError(String),
}
