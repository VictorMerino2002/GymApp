use std::sync::Arc;

use chrono::{DateTime, Utc};

use crate::{
    application::ports::repositories::{ExerciseHistoryRepository, HistoryQuery},
    domain::{
        entities::ExerciseHistory,
        value_objects::{Error, Page},
    },
};

const DEFAULT_LIMIT: u16 = 20;
const MAX_LIMIT: u16 = 100;

pub struct ListExerciseHistoryUseCase {
    pub exercise_history_repository: Arc<dyn ExerciseHistoryRepository>,
}

pub struct ListExerciseHistoryUseCaseParams {
    pub user_id: String,
    pub exercise_id: Option<String>,
    pub from: Option<DateTime<Utc>>,
    pub to: Option<DateTime<Utc>>,
    pub limit: Option<u16>,
    pub cursor: Option<String>,
}

impl ListExerciseHistoryUseCase {
    pub async fn execute(
        &self,
        params: ListExerciseHistoryUseCaseParams,
    ) -> Result<Page<ExerciseHistory>, Error> {
        let limit = params.limit.unwrap_or(DEFAULT_LIMIT);

        if !(1..=MAX_LIMIT).contains(&limit) {
            return Err(Error::bad_request(&format!(
                "limit must be between 1 and {MAX_LIMIT}"
            )));
        }

        if let (Some(from), Some(to)) = (params.from, params.to)
            && from > to
        {
            return Err(Error::bad_request("from must not be after to"));
        }

        let query = HistoryQuery {
            exercise_id: params.exercise_id,
            from: params.from,
            to: params.to,
        };

        self.exercise_history_repository
            .find_by_user(&params.user_id, &query, limit, params.cursor.as_deref())
            .await
    }
}
