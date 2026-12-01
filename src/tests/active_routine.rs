use std::sync::Arc;

use axum::http::StatusCode;
use chrono::{NaiveDate, Utc};

use crate::{
    application::{
        ports::repositories::{RoutineRepository, UserRepository},
        use_cases::{
            me::{
                ActiveRoutineView, GetActiveRoutineUseCase, GetActiveRoutineUseCaseParams,
                StartActiveRoutineUseCase, StartActiveRoutineUseCaseParams,
                StopActiveRoutineUseCase, StopActiveRoutineUseCaseParams,
            },
            sessions::{CompleteSessionUseCase, CompleteSessionUseCaseParams},
        },
    },
    domain::{
        entities::{ActiveRoutine, Routine, SessionRef},
        value_objects::{Author, DifficultyLevel, Error},
    },
    tests::support::{
        InMemoryActivityRepository, InMemoryRoutineRepository, InMemorySessionRepository,
        InMemoryUserRepository, session, user,
    },
};

fn date(year: i32, month: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(year, month, day).unwrap()
}

fn routine(id: &str, session_ids: &[&str], weeks: u16) -> Routine {
    let author = Author {
        user_id: "u1".to_string(),
        user_name: "alice".to_string(),
    };
    let sessions = session_ids
        .iter()
        .map(|session_id| SessionRef {
            session_id: session_id.to_string(),
            name: session_id.to_uppercase(),
        })
        .collect();
    let mut routine = Routine::new("PPL", author, DifficultyLevel::Medium, weeks, "", sessions);
    routine.id = id.to_string();
    routine
}

#[test]
fn next_session_follows_the_routine_order_and_wraps() {
    let routine = routine("r1", &["a", "b", "c"], 4);
    let mut active = ActiveRoutine::start("r1", date(2024, 1, 1));

    assert_eq!(active.next_session(&routine).unwrap().session_id, "a");
    assert!(active.record_session(&routine, "a"));
    assert!(active.record_session(&routine, "b"));
    assert!(active.record_session(&routine, "c"));

    assert_eq!(active.next_session(&routine).unwrap().session_id, "a");
    assert_eq!(active.sessions_completed, 3);
}

#[test]
fn completing_a_later_session_skips_ahead() {
    let routine = routine("r1", &["a", "b", "c"], 4);
    let mut active = ActiveRoutine::start("r1", date(2024, 1, 1));

    assert!(active.record_session(&routine, "c"));

    assert_eq!(active.next_session(&routine).unwrap().session_id, "a");
}

#[test]
fn repeated_sessions_advance_to_the_nearest_occurrence() {
    let routine = routine("r1", &["a", "b", "a", "c"], 4);
    let mut active = ActiveRoutine::start("r1", date(2024, 1, 1));

    active.record_session(&routine, "a");
    active.record_session(&routine, "b");
    active.record_session(&routine, "a");

    assert_eq!(active.next_session(&routine).unwrap().session_id, "c");
}

#[test]
fn sessions_outside_the_routine_do_not_advance() {
    let routine = routine("r1", &["a", "b"], 4);
    let mut active = ActiveRoutine::start("r1", date(2024, 1, 1));

    assert!(!active.record_session(&routine, "z"));
    assert!(!active.record_session(&self::routine("r2", &["a"], 4), "a"));

    assert_eq!(active.next_index, 0);
    assert_eq!(active.sessions_completed, 0);
}

#[test]
fn edited_routines_keep_the_next_position_in_range() {
    let mut active = ActiveRoutine::start("r1", date(2024, 1, 1));
    active.next_index = 5;

    let routine = routine("r1", &["a", "b"], 4);

    assert_eq!(active.next_position(&routine), Some(1));
    assert_eq!(active.next_position(&self::routine("r1", &[], 4)), None);
}

#[test]
fn weeks_count_from_the_start_day() {
    let routine = routine("r1", &["a"], 2);
    let active = ActiveRoutine::start("r1", date(2024, 1, 3));

    assert_eq!(active.current_week(date(2024, 1, 3)), 1);
    assert_eq!(active.current_week(date(2024, 1, 9)), 1);
    assert_eq!(active.current_week(date(2024, 1, 10)), 2);
    assert!(!active.is_finished(&routine, date(2024, 1, 16)));
    assert!(active.is_finished(&routine, date(2024, 1, 17)));
}

struct Context {
    users: Arc<InMemoryUserRepository>,
    routines: Arc<InMemoryRoutineRepository>,
    sessions: Arc<InMemorySessionRepository>,
}

impl Context {
    async fn new() -> Self {
        let context = Self {
            users: Arc::new(InMemoryUserRepository::with(vec![user("u1", "alice")])),
            routines: Arc::default(),
            sessions: Arc::new(InMemorySessionRepository::with(vec![
                session("a", "A"),
                session("b", "B"),
                session("z", "Z"),
            ])),
        };
        context
            .routines
            .save(&routine("r1", &["a", "b"], 4))
            .await
            .unwrap();
        context
            .routines
            .save(&routine("empty", &[], 4))
            .await
            .unwrap();
        context
    }

    async fn start(&self, routine_id: &str) -> Result<ActiveRoutineView, Error> {
        StartActiveRoutineUseCase {
            user_repository: self.users.clone(),
            routine_repository: self.routines.clone(),
        }
        .execute(StartActiveRoutineUseCaseParams {
            user_id: "u1".to_string(),
            routine_id: routine_id.to_string(),
        })
        .await
    }

    async fn get(&self) -> Option<ActiveRoutineView> {
        GetActiveRoutineUseCase {
            user_repository: self.users.clone(),
            routine_repository: self.routines.clone(),
        }
        .execute(GetActiveRoutineUseCaseParams {
            user_id: "u1".to_string(),
        })
        .await
        .unwrap()
    }

    async fn complete(&self, session_id: &str) -> bool {
        CompleteSessionUseCase {
            session_repository: self.sessions.clone(),
            user_repository: self.users.clone(),
            activity_repository: Arc::new(InMemoryActivityRepository::default()),
            routine_repository: self.routines.clone(),
        }
        .execute(CompleteSessionUseCaseParams {
            user_id: "u1".to_string(),
            session_id: session_id.to_string(),
        })
        .await
        .unwrap()
        .routine_advanced
    }
}

#[tokio::test]
async fn starting_a_routine_makes_its_first_session_next() {
    let context = Context::new().await;

    let view = context.start("r1").await.unwrap();

    assert_eq!(view.routine.id, "r1");
    assert_eq!(view.started_on, Utc::now().date_naive());
    assert_eq!(view.current_week, 1);
    assert_eq!(view.total_weeks, 4);
    assert!(!view.finished);
    assert_eq!(view.next_session.unwrap().session_id, "a");
    assert_eq!(context.get().await.unwrap().routine.id, "r1");
}

#[tokio::test]
async fn starting_requires_an_existing_routine_with_sessions() {
    let context = Context::new().await;

    assert_eq!(
        context.start("ghost").await.unwrap_err().code,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        context.start("empty").await.unwrap_err().code,
        StatusCode::BAD_REQUEST
    );
    assert!(context.get().await.is_none());
}

#[tokio::test]
async fn completing_sessions_advances_the_active_routine() {
    let context = Context::new().await;
    context.start("r1").await.unwrap();

    assert!(context.complete("a").await);
    assert_eq!(
        context
            .get()
            .await
            .unwrap()
            .next_session
            .unwrap()
            .session_id,
        "b"
    );

    assert!(!context.complete("z").await);
    let view = context.get().await.unwrap();
    assert_eq!(view.next_session.unwrap().session_id, "b");
    assert_eq!(view.sessions_completed, 1);
}

#[tokio::test]
async fn completing_without_an_active_routine_still_works() {
    let context = Context::new().await;

    assert!(!context.complete("a").await);
    assert_eq!(
        context
            .users
            .find_by_id("u1")
            .await
            .unwrap()
            .unwrap()
            .stats
            .sessions_done,
        1
    );
}

#[tokio::test]
async fn restarting_resets_the_progress_and_stopping_clears_it() {
    let context = Context::new().await;
    context.start("r1").await.unwrap();
    context.complete("a").await;

    let restarted = context.start("r1").await.unwrap();
    assert_eq!(restarted.sessions_completed, 0);
    assert_eq!(restarted.next_session.unwrap().session_id, "a");

    StopActiveRoutineUseCase {
        user_repository: context.users.clone(),
    }
    .execute(StopActiveRoutineUseCaseParams {
        user_id: "u1".to_string(),
    })
    .await
    .unwrap();

    assert!(context.get().await.is_none());
}

#[tokio::test]
async fn a_deleted_routine_is_no_longer_active() {
    let context = Context::new().await;
    context.start("r1").await.unwrap();

    context.routines.delete("r1").await.unwrap();

    assert!(context.get().await.is_none());
}
