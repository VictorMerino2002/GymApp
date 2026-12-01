use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use crate::domain::entities::{Routine, SessionRef};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActiveRoutine {
    pub routine_id: String,
    pub started_on: NaiveDate,
    #[serde(default)]
    pub next_index: u32,
    #[serde(default)]
    pub sessions_completed: u32,
}

impl ActiveRoutine {
    pub fn start(routine_id: impl Into<String>, today: NaiveDate) -> Self {
        Self {
            routine_id: routine_id.into(),
            started_on: today,
            next_index: 0,
            sessions_completed: 0,
        }
    }

    pub fn next_position(&self, routine: &Routine) -> Option<usize> {
        let total = routine.sessions.len();
        (total > 0).then(|| self.next_index as usize % total)
    }

    pub fn next_session<'a>(&self, routine: &'a Routine) -> Option<&'a SessionRef> {
        self.next_position(routine)
            .map(|position| &routine.sessions[position])
    }

    pub fn record_session(&mut self, routine: &Routine, session_id: &str) -> bool {
        if routine.id != self.routine_id {
            return false;
        }
        let Some(start) = self.next_position(routine) else {
            return false;
        };
        let total = routine.sessions.len();
        let found = (0..total)
            .map(|offset| (start + offset) % total)
            .find(|&position| routine.sessions[position].session_id == session_id);

        match found {
            Some(position) => {
                self.next_index = ((position + 1) % total) as u32;
                self.sessions_completed += 1;
                true
            }
            None => false,
        }
    }

    pub fn current_week(&self, today: NaiveDate) -> u32 {
        let days = (today - self.started_on).num_days().max(0);
        (days / 7) as u32 + 1
    }

    pub fn is_finished(&self, routine: &Routine, today: NaiveDate) -> bool {
        self.current_week(today) > u32::from(routine.duration_weeks)
    }
}
