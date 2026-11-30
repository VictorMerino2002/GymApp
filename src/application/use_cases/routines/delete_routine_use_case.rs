use std::sync::Arc;

use crate::{
    application::ports::repositories::{FavRoutineRepository, RoutineRepository},
    domain::value_objects::{Error, Role},
};

pub struct DeleteRoutineUseCase {
    pub routine_repository: Arc<dyn RoutineRepository>,
    pub fav_routine_repository: Arc<dyn FavRoutineRepository>,
}

pub struct DeleteRoutineUseCaseParams {
    pub user_id: String,
    pub role: Role,
    pub id: String,
}

impl DeleteRoutineUseCase {
    pub async fn execute(&self, params: DeleteRoutineUseCaseParams) -> Result<(), Error> {
        let routine = self
            .routine_repository
            .find_by_id(&params.id)
            .await?
            .ok_or_else(|| Error::not_found("Routine not found"))?;

        if !routine.can_be_managed_by(&params.user_id, params.role) {
            return Err(Error::forbidden("You can only delete your own routines"));
        }

        self.fav_routine_repository
            .delete_by_routine(&params.id)
            .await?;

        self.routine_repository.delete(&params.id).await
    }
}
