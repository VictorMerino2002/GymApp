use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex},
};

use async_trait::async_trait;

use crate::{
    application::ports::repositories::ExerciseRepository,
    domain::{entities::Exercise, value_objects::Error},
};

#[derive(Default)]
pub struct InMemoryExerciseRepository {
    exercises: Mutex<BTreeMap<String, Exercise>>,
}

impl InMemoryExerciseRepository {
    pub fn with(exercises: Vec<Exercise>) -> Self {
        let repository = Self::default();
        for exercise in exercises {
            repository.insert(exercise);
        }
        repository
    }

    pub fn insert(&self, exercise: Exercise) {
        self.exercises
            .lock()
            .unwrap()
            .insert(exercise.id.clone(), exercise);
    }

    pub fn get(&self, id: &str) -> Option<Exercise> {
        self.exercises.lock().unwrap().get(id).cloned()
    }
}

#[async_trait]
impl ExerciseRepository for InMemoryExerciseRepository {
    async fn find_by_id(&self, id: &str) -> Result<Option<Exercise>, Error> {
        Ok(self.get(id))
    }

    async fn find_by_ids(&self, ids: &[String]) -> Result<Vec<Exercise>, Error> {
        let exercises = self.exercises.lock().unwrap();
        Ok(ids
            .iter()
            .filter_map(|id| exercises.get(id).cloned())
            .collect())
    }

    async fn find_all(&self) -> Result<Arc<Vec<Exercise>>, Error> {
        Ok(Arc::new(
            self.exercises.lock().unwrap().values().cloned().collect(),
        ))
    }

    async fn save(&self, exercise: &Exercise) -> Result<(), Error> {
        self.insert(exercise.clone());
        Ok(())
    }

    async fn delete(&self, id: &str) -> Result<(), Error> {
        self.exercises.lock().unwrap().remove(id);
        Ok(())
    }
}
