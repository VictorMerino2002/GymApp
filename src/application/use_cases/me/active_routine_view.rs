use chrono::NaiveDate;
use serde::Serialize;

use crate::domain::entities::{ActiveRoutine, Routine, SessionRef};

#[derive(Debug, Serialize)]
pub struct ActiveRoutineView {
    pub routine: Routine,
    pub started_on: NaiveDate,
    pub current_week: u32,
    pub total_weeks: u16,
    pub finished: bool,
    pub sessions_completed: u32,
    pub next_position: Option<usize>,
    pub next_session: Option<SessionRef>,
}

impl ActiveRoutineView {
    pub fn new(active: &ActiveRoutine, routine: Routine, today: NaiveDate) -> Self {
        Self {
            started_on: active.started_on,
            current_week: active.current_week(today),
            total_weeks: routine.duration_weeks,
            finished: active.is_finished(&routine, today),
            sessions_completed: active.sessions_completed,
            next_position: active.next_position(&routine),
            next_session: active.next_session(&routine).cloned(),
            routine,
        }
    }
}
