use std::sync::Arc;

use async_trait::async_trait;

use crate::domain::{entities::Exercise, value_objects::Error};

#[async_trait]
pub trait ExerciseRepository: Send + Sync {
    async fn find_by_id(&self, id: &str) -> Result<Option<Exercise>, Error>;
    async fn find_by_ids(&self, ids: &[String]) -> Result<Vec<Exercise>, Error>;
    async fn find_all(&self) -> Result<Arc<Vec<Exercise>>, Error>;
    async fn save(&self, exercise: &Exercise) -> Result<(), Error>;
    async fn delete(&self, id: &str) -> Result<(), Error>;
}
