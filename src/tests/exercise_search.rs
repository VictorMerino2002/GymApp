use std::{sync::Arc, time::Duration};

use axum::http::StatusCode;

use crate::{
    application::{
        ports::repositories::ExerciseRepository,
        use_cases::exercises::{ListExercisesUseCase, ListExercisesUseCaseParams},
    },
    domain::{
        entities::{Exercise, ExerciseQuery, fold, search_exercises},
        value_objects::Muscle,
    },
    infrastructure::adapters::repositories::CachedExerciseRepository,
    tests::support::{InMemoryExerciseRepository, exercise},
};

fn catalogue() -> Vec<Exercise> {
    vec![
        exercise("1", "dumbbell bench press", vec![Muscle::Chest]),
        exercise("2", "barbell bench press", vec![Muscle::Chest]),
        exercise("3", "bench dip", vec![Muscle::Triceps]),
        exercise("4", "Sentadilla búlgara", vec![Muscle::Quadriceps]),
        exercise("5", "close grip press", vec![Muscle::Triceps]),
        exercise("6", "Arnold press", vec![Muscle::FrontDelts]),
    ]
}

fn names(items: &[Exercise]) -> Vec<&str> {
    items
        .iter()
        .map(|exercise| exercise.name.as_str())
        .collect()
}

fn by_name(name: &str) -> ExerciseQuery {
    ExerciseQuery {
        name: Some(name.to_string()),
        ..ExerciseQuery::default()
    }
}

#[test]
fn folding_ignores_case_and_accents() {
    assert_eq!(fold("Sentadilla BÚLGARA con Ñ"), "sentadilla bulgara con n");
}

#[test]
fn without_name_results_are_sorted_alphabetically() {
    let page = search_exercises(&catalogue(), &ExerciseQuery::default(), 10, None);

    assert_eq!(
        names(&page.items),
        [
            "Arnold press",
            "barbell bench press",
            "bench dip",
            "close grip press",
            "dumbbell bench press",
            "Sentadilla búlgara",
        ]
    );
    assert_eq!(page.next_cursor, None);
}

#[test]
fn name_search_needs_every_word_and_ranks_prefix_matches_first() {
    let page = search_exercises(&catalogue(), &by_name("Bench"), 10, None);
    assert_eq!(
        names(&page.items),
        ["bench dip", "barbell bench press", "dumbbell bench press"]
    );

    let page = search_exercises(&catalogue(), &by_name("press bench"), 10, None);
    assert_eq!(
        names(&page.items),
        ["barbell bench press", "dumbbell bench press"]
    );

    let page = search_exercises(&catalogue(), &by_name("PRESS"), 10, None);
    assert_eq!(
        names(&page.items),
        [
            "Arnold press",
            "barbell bench press",
            "close grip press",
            "dumbbell bench press",
        ]
    );
}

#[test]
fn name_search_ignores_accents() {
    let page = search_exercises(&catalogue(), &by_name("bulgara"), 10, None);
    assert_eq!(names(&page.items), ["Sentadilla búlgara"]);

    let page = search_exercises(&catalogue(), &by_name("  "), 10, None);
    assert_eq!(page.items.len(), 6);
}

#[test]
fn name_search_combines_with_filters() {
    let query = ExerciseQuery {
        name: Some("press".to_string()),
        muscle: Some(Muscle::Triceps),
        ..ExerciseQuery::default()
    };

    let page = search_exercises(&catalogue(), &query, 10, None);

    assert_eq!(names(&page.items), ["close grip press"]);
}

#[test]
fn cursor_continues_after_the_last_item_of_the_ranked_order() {
    let query = by_name("press");
    let mut seen = Vec::new();
    let mut cursor: Option<String> = None;

    loop {
        let page = search_exercises(&catalogue(), &query, 1, cursor.as_deref());
        seen.extend(page.items.into_iter().map(|exercise| exercise.id));
        match page.next_cursor {
            Some(next) => cursor = Some(next),
            None => break,
        }
    }

    assert_eq!(seen, ["6", "2", "5", "1"]);
}

#[test]
fn malformed_cursors_start_from_the_beginning() {
    let page = search_exercises(&catalogue(), &ExerciseQuery::default(), 1, Some("zz"));

    assert_eq!(names(&page.items), ["Arnold press"]);
}

#[tokio::test]
async fn list_exercises_searches_by_name_and_validates_its_length() {
    let repository = Arc::new(InMemoryExerciseRepository::with(catalogue()));
    let use_case = ListExercisesUseCase {
        exercise_repository: repository,
    };
    let params = |name: String| ListExercisesUseCaseParams {
        limit: None,
        cursor: None,
        name: Some(name),
        muscle: None,
        category: None,
        equipment: None,
    };

    let found = use_case.execute(params("dip".to_string())).await.unwrap();
    assert_eq!(names(&found.items), ["bench dip"]);

    let too_long = use_case.execute(params("a".repeat(101))).await.unwrap_err();
    assert_eq!(too_long.code, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn cached_catalogue_is_reused_and_refreshed_after_writes() {
    let inner = Arc::new(InMemoryExerciseRepository::with(catalogue()));
    let cached = CachedExerciseRepository::new(inner.clone(), Duration::from_secs(60));

    let first = cached.find_all().await.unwrap();
    inner
        .save(&exercise("7", "face pull", vec![Muscle::RearDelts]))
        .await
        .unwrap();
    let still_cached = cached.find_all().await.unwrap();

    assert!(Arc::ptr_eq(&first, &still_cached));
    assert_eq!(still_cached.len(), 6);

    cached
        .save(&exercise("8", "plank", vec![Muscle::Abs]))
        .await
        .unwrap();

    assert_eq!(cached.find_all().await.unwrap().len(), 8);
}

#[tokio::test]
async fn cached_catalogue_expires_after_its_ttl() {
    let inner = Arc::new(InMemoryExerciseRepository::with(catalogue()));
    let cached = CachedExerciseRepository::new(inner.clone(), Duration::ZERO);

    cached.find_all().await.unwrap();
    inner.delete("1").await.unwrap();

    assert_eq!(cached.find_all().await.unwrap().len(), 5);
}
