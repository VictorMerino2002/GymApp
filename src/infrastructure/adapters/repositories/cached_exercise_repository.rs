use std::{
    sync::{Arc, RwLock},
    time::{Duration, Instant},
};

use async_trait::async_trait;

use crate::{
    application::ports::repositories::ExerciseRepository,
    domain::{entities::Exercise, value_objects::Error},
};

type Snapshot = (Instant, Arc<Vec<Exercise>>);

pub struct CachedExerciseRepository {
    inner: Arc<dyn ExerciseRepository>,
    ttl: Duration,
    snapshot: RwLock<Option<Snapshot>>,
}

impl CachedExerciseRepository {
    pub fn new(inner: Arc<dyn ExerciseRepository>, ttl: Duration) -> Self {
        Self {
            inner,
            ttl,
            snapshot: RwLock::new(None),
        }
    }

    fn fresh(&self) -> Option<Arc<Vec<Exercise>>> {
        let snapshot = self.snapshot.read().ok()?;
        snapshot
            .as_ref()
            .filter(|(loaded_at, _)| loaded_at.elapsed() < self.ttl)
            .map(|(_, exercises)| Arc::clone(exercises))
    }

    fn invalidate(&self) {
        if let Ok(mut snapshot) = self.snapshot.write() {
            *snapshot = None;
        }
    }
}

#[async_trait]
impl ExerciseRepository for CachedExerciseRepository {
    async fn find_by_id(&self, id: &str) -> Result<Option<Exercise>, Error> {
        self.inner.find_by_id(id).await
    }

    async fn find_by_ids(&self, ids: &[String]) -> Result<Vec<Exercise>, Error> {
        self.inner.find_by_ids(ids).await
    }

    async fn find_all(&self) -> Result<Arc<Vec<Exercise>>, Error> {
        if let Some(exercises) = self.fresh() {
            return Ok(exercises);
        }

        let exercises = self.inner.find_all().await?;
        if let Ok(mut snapshot) = self.snapshot.write() {
            *snapshot = Some((Instant::now(), Arc::clone(&exercises)));
        }
        Ok(exercises)
    }

    async fn save(&self, exercise: &Exercise) -> Result<(), Error> {
        let result = self.inner.save(exercise).await;
        self.invalidate();
        result
    }

    async fn delete(&self, id: &str) -> Result<(), Error> {
        let result = self.inner.delete(id).await;
        self.invalidate();
        result
    }
}
