use std::sync::Arc;

pub struct ClientMongoPersistenceProvider {
    repository: Arc<ClientMongoRepository>,
}

impl ClientMongoPersistenceProvider {
    pub fn new(repository: Arc<ClientMongoRepository>) -> Self {
        Self { repository }
    }
}
