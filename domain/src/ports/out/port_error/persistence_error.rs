use crate::error::domain::DomainError;
use std::error::Error;

#[derive(Debug, thiserror::Error)]
pub enum PersistenceError {
    #[error("Ressources en conflit")]
    Conflict,
    #[error("Service de persistance indisponible : {0}")]
    Unavailable(Box<dyn Error + Sync + Send>),
}

impl From<PersistenceError> for DomainError {
    fn from(value: PersistenceError) -> Self {
        DomainError::PersistenceError(Box::new(value))
    }
}
