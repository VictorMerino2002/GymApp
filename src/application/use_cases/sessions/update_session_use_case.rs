use std::sync::Arc;

use crate::{
    application::{
        ports::repositories::{ExerciseRepository, SessionRepository},
        use_cases::sessions::session_exercises::{
            SessionExerciseInput, build_session_exercises, collect_muscles, exercise_ids,
            validate_session,
        },
    },
    domain::{
        entities::Session,
        value_objects::{Error, Role},
    },
};

pub struct UpdateSessionUseCase {
    pub session_repository: Arc<dyn SessionRepository>,
    pub exercise_repository: Arc<dyn ExerciseRepository>,
}

pub struct UpdateSessionUseCaseParams {
    pub user_id: String,
    pub role: Role,
    pub id: String,
    pub name: String,
    pub exercises: Vec<SessionExerciseInput>,
}

impl UpdateSessionUseCase {
    pub async fn execute(&self, params: UpdateSessionUseCaseParams) -> Result<Session, Error> {
        validate_session(&params.name, &params.exercises)?;

        let mut session = self
            .session_repository
            .find_by_id(&params.id)
            .await?
            .ok_or_else(|| Error::not_found("Session not found"))?;

        if !session.can_be_managed_by(&params.user_id, params.role) {
            return Err(Error::forbidden("You can only modify your own sessions"));
        }

        let catalog = self
            .exercise_repository
            .find_by_ids(&exercise_ids(&params.exercises))
            .await?;

        session.name = params.name.trim().to_string();
        session.exercises = build_session_exercises(params.exercises, &catalog)?;
        session.muscles = collect_muscles(&catalog);

        self.session_repository.save(&session).await?;
        Ok(session)
    }
}
