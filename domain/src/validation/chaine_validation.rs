use crate::{error::domain::DomainError, validation::etape_validation::EtapeValidation};

pub struct ChaineValidation<T> {
    etapes: Vec<Box<dyn EtapeValidation<T> + Send + Sync>>,
}

impl<T> ChaineValidation<T> {
    pub fn new() -> Self {
        Self { etapes: Vec::new() }
    }

    pub fn puis(mut self, suivante: impl EtapeValidation<T> + Send + Sync + 'static) -> Self {
        self.etapes.push(Box::new(suivante));
        self
    }

    pub fn verifier(&mut self, a_valider: &T) -> Result<(), DomainError> {
        self.etapes
            .iter()
            .try_for_each(|etape| etape.verifier(a_valider))
    }
}
