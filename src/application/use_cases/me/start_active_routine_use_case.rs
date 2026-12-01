use std::sync::Arc;

use chrono::Utc;

use crate::{
    application::{
        ports::repositories::{RoutineRepository, UserRepository},
        use_cases::{me::ActiveRoutineView, user_progress::update_user_progress},
    },
    domain::{entities::ActiveRoutine, value_objects::Error},
};

pub struct StartActiveRoutineUseCase {
    pub user_repository: Arc<dyn UserRepository>,
    pub routine_repository: Arc<dyn RoutineRepository>,
}

pub struct StartActiveRoutineUseCaseParams {
    pub user_id: String,
    pub routine_id: String,
}

impl StartActiveRoutineUseCase {
    pub async fn execute(
        &self,
        params: StartActiveRoutineUseCaseParams,
    ) -> Result<ActiveRoutineView, Error> {
        let routine = self
            .routine_repository
            .find_by_id(&params.routine_id)
            .await?
            .ok_or_else(|| Error::not_found("Routine not found"))?;

        if routine.sessions.is_empty() {
            return Err(Error::bad_request("The routine has no sessions"));
        }

        let today = Utc::now().date_naive();
        let active = ActiveRoutine::start(routine.id.clone(), today);
        let stored = active.clone();

        update_user_progress(&*self.user_repository, &params.user_id, move |user| {
            user.active_routine = Some(stored.clone());
        })
        .await?;

        Ok(ActiveRoutineView::new(&active, routine, today))
    }
}
