use std::sync::Arc;

use chrono::Utc;
use serde::Serialize;

use crate::{
    application::{
        ports::repositories::{
            ActivityRepository, RoutineRepository, SessionRepository, UserRepository,
        },
        use_cases::{
            activity_publisher::{level_up, publish_activities},
            user_progress::update_user_progress,
        },
    },
    domain::{
        entities::{ActivityKind, Routine},
        value_objects::Error,
    },
};

#[derive(Debug, Serialize)]
pub struct SessionCompletion {
    pub session_id: String,
    pub xp_awarded: u32,
    pub xp: u32,
    pub level: u32,
    pub sessions_done: u32,
    pub routine_advanced: bool,
}

pub struct CompleteSessionUseCase {
    pub session_repository: Arc<dyn SessionRepository>,
    pub user_repository: Arc<dyn UserRepository>,
    pub activity_repository: Arc<dyn ActivityRepository>,
    pub routine_repository: Arc<dyn RoutineRepository>,
}

pub struct CompleteSessionUseCaseParams {
    pub user_id: String,
    pub session_id: String,
}

impl CompleteSessionUseCase {
    pub async fn execute(
        &self,
        params: CompleteSessionUseCaseParams,
    ) -> Result<SessionCompletion, Error> {
        let session = self
            .session_repository
            .find_by_id(&params.session_id)
            .await?
            .ok_or_else(|| Error::not_found("Session not found"))?;

        let today = Utc::now().date_naive();
        let active_routine = self.active_routine(&params.user_id).await?;

        let (xp_awarded, level_before, stats, routine_advanced) =
            update_user_progress(&*self.user_repository, &params.user_id, |user| {
                let level_before = user.stats.level();
                let xp_awarded = user.complete_session(today);
                let routine_advanced = match (&mut user.active_routine, &active_routine) {
                    (Some(active), Some(routine)) => active.record_session(routine, &session.id),
                    _ => false,
                };
                (xp_awarded, level_before, user.stats, routine_advanced)
            })
            .await?;

        let mut activities = vec![ActivityKind::SessionCompleted {
            session_id: session.id,
            session_name: session.name,
        }];
        activities.extend(level_up(level_before, stats.level()));
        publish_activities(&*self.activity_repository, &params.user_id, activities).await;

        Ok(SessionCompletion {
            session_id: params.session_id,
            xp_awarded,
            xp: stats.xp,
            level: stats.level(),
            sessions_done: stats.sessions_done,
            routine_advanced,
        })
    }

    async fn active_routine(&self, user_id: &str) -> Result<Option<Routine>, Error> {
        let routine_id = self
            .user_repository
            .find_by_id(user_id)
            .await?
            .and_then(|user| user.active_routine)
            .map(|active| active.routine_id);

        match routine_id {
            Some(routine_id) => self.routine_repository.find_by_id(&routine_id).await,
            None => Ok(None),
        }
    }
}
