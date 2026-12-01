use std::sync::Arc;

use chrono::Utc;

use crate::{
    application::{
        ports::repositories::{RoutineRepository, UserRepository},
        use_cases::me::ActiveRoutineView,
    },
    domain::value_objects::Error,
};

pub struct GetActiveRoutineUseCase {
    pub user_repository: Arc<dyn UserRepository>,
    pub routine_repository: Arc<dyn RoutineRepository>,
}

pub struct GetActiveRoutineUseCaseParams {
    pub user_id: String,
}

impl GetActiveRoutineUseCase {
    pub async fn execute(
        &self,
        params: GetActiveRoutineUseCaseParams,
    ) -> Result<Option<ActiveRoutineView>, Error> {
        let user = self
            .user_repository
            .find_by_id(&params.user_id)
            .await?
            .ok_or_else(|| Error::unauthorized("User not found"))?;

        let Some(active) = user.active_routine else {
            return Ok(None);
        };

        let routine = self
            .routine_repository
            .find_by_id(&active.routine_id)
            .await?;

        Ok(
            routine
                .map(|routine| ActiveRoutineView::new(&active, routine, Utc::now().date_naive())),
        )
    }
}
