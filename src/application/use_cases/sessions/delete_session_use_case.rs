use std::sync::Arc;

use crate::{
    application::ports::repositories::{FavSessionRepository, SessionRepository},
    domain::value_objects::{Error, Role},
};

pub struct DeleteSessionUseCase {
    pub session_repository: Arc<dyn SessionRepository>,
    pub fav_session_repository: Arc<dyn FavSessionRepository>,
}

pub struct DeleteSessionUseCaseParams {
    pub user_id: String,
    pub role: Role,
    pub id: String,
}

impl DeleteSessionUseCase {
    pub async fn execute(&self, params: DeleteSessionUseCaseParams) -> Result<(), Error> {
        let session = self
            .session_repository
            .find_by_id(&params.id)
            .await?
            .ok_or_else(|| Error::not_found("Session not found"))?;

        if !session.can_be_managed_by(&params.user_id, params.role) {
            return Err(Error::forbidden("You can only delete your own sessions"));
        }

        self.fav_session_repository
            .delete_by_session(&params.id)
            .await?;

        self.session_repository.delete(&params.id).await
    }
}
