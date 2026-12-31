use mongodb::options::{Collation, CollationStrength};

pub mod client_mongo_persistence_provider;
pub mod contrat_mongo_persistence_provider;
pub mod vehicule_mongo_persistence_provider;
fn collation_fr() -> Collation {
    Collation::builder()
        .locale("fr".to_string())
        .strength(CollationStrength::Secondary)
        .build()
}
