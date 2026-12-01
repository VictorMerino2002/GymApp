use std::sync::Arc;

use axum::http::StatusCode;
use chrono::{DateTime, Duration, TimeZone, Utc};

use crate::{
    application::{
        ports::repositories::ExerciseHistoryRepository,
        use_cases::exercise_history::{
            ListExerciseHistoryUseCase, ListExerciseHistoryUseCaseParams,
        },
    },
    domain::entities::{ExerciseHistory, history_id_range},
    tests::support::InMemoryExerciseHistoryRepository,
};

fn at(day: u32, hour: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 11, day, hour, 0, 0).unwrap()
}

fn entry(exercise_id: &str, performed_at: DateTime<Utc>) -> ExerciseHistory {
    ExerciseHistory::new("u1", exercise_id, None, performed_at, Some(50.0), Some(10))
}

#[test]
fn id_range_brackets_ids_generated_inside_it() {
    let (lower, upper) = history_id_range(Some(at(10, 0)), Some(at(20, 0)));

    let inside = entry("bench", at(15, 12)).id;
    let first = entry("bench", at(10, 0)).id;
    let before = entry("bench", at(9, 23)).id;
    let after = entry("bench", at(20, 0) + Duration::milliseconds(1)).id;

    assert!(lower <= inside && inside <= upper);
    assert!(lower <= first);
    assert!(before < lower);
    assert!(after > upper);
}

#[test]
fn open_ranges_cover_everything() {
    let (lower, upper) = history_id_range(None, None);
    let id = entry("bench", at(15, 12)).id;

    assert!(lower < id && id < upper);
}

async fn list(
    repository: &Arc<InMemoryExerciseHistoryRepository>,
    exercise_id: Option<&str>,
    from: Option<DateTime<Utc>>,
    to: Option<DateTime<Utc>>,
) -> Result<Vec<String>, crate::domain::value_objects::Error> {
    let page = ListExerciseHistoryUseCase {
        exercise_history_repository: repository.clone(),
    }
    .execute(ListExerciseHistoryUseCaseParams {
        user_id: "u1".to_string(),
        exercise_id: exercise_id.map(str::to_string),
        from,
        to,
        limit: None,
        cursor: None,
    })
    .await?;
    Ok(page.items.into_iter().map(|e| e.exercise_id).collect())
}

#[tokio::test]
async fn history_can_be_limited_to_a_date_range_and_exercise() {
    let repository = Arc::new(InMemoryExerciseHistoryRepository::default());
    for (exercise, day) in [("squat", 5), ("bench", 12), ("squat", 14), ("bench", 25)] {
        repository
            .save(&entry(exercise, at(day, 18)))
            .await
            .unwrap();
    }

    let range = list(&repository, None, Some(at(10, 0)), Some(at(20, 0)))
        .await
        .unwrap();
    assert_eq!(range, ["bench", "squat"]);

    let squats_in_range = list(&repository, Some("squat"), Some(at(10, 0)), None)
        .await
        .unwrap();
    assert_eq!(squats_in_range, ["squat"]);

    let reversed = list(&repository, None, Some(at(20, 0)), Some(at(10, 0))).await;
    assert_eq!(reversed.unwrap_err().code, StatusCode::BAD_REQUEST);
}
