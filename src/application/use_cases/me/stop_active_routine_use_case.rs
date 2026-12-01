use std::sync::Arc;

use crate::{
    application::{
        ports::repositories::UserRepository, use_cases::user_progress::update_user_progress,
    },
    domain::value_objects::Error,
};

pub struct StopActiveRoutineUseCase {
    pub user_repository: Arc<dyn UserRepository>,
}

pub struct StopActiveRoutineUseCaseParams {
    pub user_id: String,
}

impl StopActiveRoutineUseCase {
    pub async fn execute(&self, params: StopActiveRoutineUseCaseParams) -> Result<(), Error> {
        update_user_progress(&*self.user_repository, &params.user_id, |user| {
            user.active_routine = None;
        })
        .await
    }
}
