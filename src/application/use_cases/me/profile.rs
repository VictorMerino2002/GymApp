use std::collections::HashMap;

use chrono::NaiveDate;
use serde::Serialize;

use crate::domain::{
    entities::{DAILY_XP_CAP, PersonalRecord, User, xp_for_level},
    value_objects::Role,
};

#[derive(Debug, Serialize)]
pub struct Profile {
    pub id: String,
    pub username: String,
    pub picture_url: Option<String>,
    pub role: Role,
    pub stats: ProfileStats,
    pub personal_records: HashMap<String, PersonalRecord>,
}

#[derive(Debug, Serialize)]
pub struct ProfileStats {
    pub level: u32,
    pub xp: u32,
    pub current_level_xp: u32,
    pub next_level_xp: u32,
    pub exercises_done: u32,
    pub sessions_done: u32,
    pub streak_weeks: u32,
    pub last_workout_date: Option<NaiveDate>,
    pub xp_today: u32,
    pub daily_xp_cap: u32,
}

impl Profile {
    pub fn new(user: User, today: NaiveDate) -> Self {
        let level = user.stats.level();

        Self {
            id: user.id,
            username: user.username,
            picture_url: user.picture_url,
            role: user.role,
            stats: ProfileStats {
                level,
                xp: user.stats.xp,
                current_level_xp: xp_for_level(level),
                next_level_xp: xp_for_level(level + 1),
                exercises_done: user.stats.exercises_done,
                sessions_done: user.stats.sessions_done,
                streak_weeks: user.stats.streak_on(today),
                last_workout_date: user.stats.last_workout_date,
                xp_today: user.stats.xp_on(today),
                daily_xp_cap: DAILY_XP_CAP,
            },
            personal_records: user.personal_records,
        }
    }
}
