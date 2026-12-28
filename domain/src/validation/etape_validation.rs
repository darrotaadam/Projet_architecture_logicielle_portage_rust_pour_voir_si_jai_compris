use std::sync::Arc;

use crate::error::domain::DomainError;

pub trait EtapeValidation<T> {
    fn verifier(&self, a_valider: &T) -> Result<(), DomainError>;
}
