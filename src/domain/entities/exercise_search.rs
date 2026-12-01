use crate::domain::{
    entities::Exercise,
    value_objects::{Equipment, ExerciseCategory, Muscle, Page},
};

const SEPARATOR: char = '\u{1f}';

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ExerciseQuery {
    pub name: Option<String>,
    pub muscle: Option<Muscle>,
    pub category: Option<ExerciseCategory>,
    pub equipment: Option<Equipment>,
}

pub fn fold(text: &str) -> String {
    text.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'á' | 'à' | 'ä' | 'â' | 'ã' => 'a',
            'é' | 'è' | 'ë' | 'ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' | 'õ' => 'o',
            'ú' | 'ù' | 'ü' | 'û' => 'u',
            'ñ' => 'n',
            'ç' => 'c',
            other => other,
        })
        .collect()
}

struct NameMatcher {
    phrase: String,
    terms: Vec<String>,
}

impl NameMatcher {
    fn new(name: &str) -> Option<Self> {
        let phrase = fold(name.trim());
        let terms: Vec<String> = phrase.split_whitespace().map(str::to_string).collect();
        (!terms.is_empty()).then_some(Self { phrase, terms })
    }

    fn rank(&self, folded_name: &str) -> Option<u8> {
        if !self
            .terms
            .iter()
            .all(|term| folded_name.contains(term.as_str()))
        {
            return None;
        }
        if folded_name.starts_with(&self.phrase) {
            return Some(0);
        }
        let first = &self.terms[0];
        if folded_name
            .split_whitespace()
            .any(|word| word.starts_with(first.as_str()))
        {
            return Some(1);
        }
        Some(2)
    }
}

impl ExerciseQuery {
    fn matches_filters(&self, exercise: &Exercise) -> bool {
        self.muscle.is_none_or(|muscle| {
            exercise.primary_muscles.contains(&muscle)
                || exercise.secondary_muscles.contains(&muscle)
        }) && self
            .category
            .is_none_or(|category| exercise.category == category)
            && self
                .equipment
                .is_none_or(|equipment| exercise.equipment.contains(&equipment))
    }
}

fn sort_key(rank: u8, folded_name: &str, id: &str) -> String {
    format!("{rank}{SEPARATOR}{folded_name}{SEPARATOR}{id}")
}

fn encode_cursor(key: &str) -> String {
    key.bytes().map(|byte| format!("{byte:02x}")).collect()
}

fn decode_cursor(cursor: &str) -> Option<String> {
    if !cursor.len().is_multiple_of(2) {
        return None;
    }
    let bytes = (0..cursor.len())
        .step_by(2)
        .map(|index| u8::from_str_radix(cursor.get(index..index + 2)?, 16).ok())
        .collect::<Option<Vec<u8>>>()?;
    String::from_utf8(bytes).ok()
}

pub fn search_exercises(
    catalogue: &[Exercise],
    query: &ExerciseQuery,
    limit: usize,
    cursor: Option<&str>,
) -> Page<Exercise> {
    let matcher = query.name.as_deref().and_then(NameMatcher::new);
    let after = cursor.and_then(decode_cursor);

    let mut matches: Vec<(String, &Exercise)> = catalogue
        .iter()
        .filter(|exercise| query.matches_filters(exercise))
        .filter_map(|exercise| {
            let folded_name = fold(&exercise.name);
            let rank = match &matcher {
                Some(matcher) => matcher.rank(&folded_name)?,
                None => 0,
            };
            Some((sort_key(rank, &folded_name, &exercise.id), exercise))
        })
        .filter(|(key, _)| after.as_ref().is_none_or(|after| key > after))
        .collect();

    matches.sort_by(|(a, _), (b, _)| a.cmp(b));

    let has_more = matches.len() > limit;
    matches.truncate(limit);

    Page {
        next_cursor: has_more
            .then(|| matches.last().map(|(key, _)| encode_cursor(key)))
            .flatten(),
        items: matches
            .into_iter()
            .map(|(_, exercise)| exercise.clone())
            .collect(),
    }
}
