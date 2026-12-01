use std::sync::Arc;

use crate::{
    application::ports::repositories::ExerciseRepository,
    domain::{
        entities::{Exercise, ExerciseQuery, search_exercises},
        value_objects::{Equipment, Error, ExerciseCategory, Muscle, Page},
    },
};

const DEFAULT_LIMIT: u16 = 20;
const MAX_LIMIT: u16 = 100;
const MAX_NAME_LENGTH: usize = 100;

pub struct ListExercisesUseCase {
    pub exercise_repository: Arc<dyn ExerciseRepository>,
}

pub struct ListExercisesUseCaseParams {
    pub limit: Option<u16>,
    pub cursor: Option<String>,
    pub name: Option<String>,
    pub muscle: Option<Muscle>,
    pub category: Option<ExerciseCategory>,
    pub equipment: Option<Equipment>,
}

impl ListExercisesUseCase {
    pub async fn execute(
        &self,
        params: ListExercisesUseCaseParams,
    ) -> Result<Page<Exercise>, Error> {
        let limit = params.limit.unwrap_or(DEFAULT_LIMIT);

        if !(1..=MAX_LIMIT).contains(&limit) {
            return Err(Error::bad_request(&format!(
                "limit must be between 1 and {MAX_LIMIT}"
            )));
        }

        let name = params
            .name
            .map(|name| name.trim().to_string())
            .filter(|name| !name.is_empty());

        if name
            .as_ref()
            .is_some_and(|name| name.chars().count() > MAX_NAME_LENGTH)
        {
            return Err(Error::bad_request(&format!(
                "name must be at most {MAX_NAME_LENGTH} characters"
            )));
        }

        let catalogue = self.exercise_repository.find_all().await?;
        let query = ExerciseQuery {
            name,
            muscle: params.muscle,
            category: params.category,
            equipment: params.equipment,
        };

        Ok(search_exercises(
            &catalogue,
            &query,
            usize::from(limit),
            params.cursor.as_deref(),
        ))
    }
}
