//! Canonical workflow and completion semantics.
//!
//! Workflow `state` is configurable project data. Completion archives a task
//! into Logs; it is not another workflow state.

use std::cmp::Ordering;

use yaml_rust2::Yaml;

use super::document::{parse_field_values, Document};
use super::ids::compare_ids;

pub(crate) const DEFAULT_STATES: &[&str] = &["todo", "in-progress", "validation"];
pub(crate) const LEGACY_REVIEW_STATE: &str = "review";
pub(crate) const VALIDATION_STATE: &str = "validation";
pub(crate) const RESOLUTION_OUTCOME_COMPLETED: &str = "completed";
pub(crate) const RESOLUTION_OUTCOME_CANCELED: &str = "canceled";
pub(crate) const RESOLUTION_OUTCOME_FAILED: &str = "failed";

#[derive(Debug, Clone, Default)]
pub(crate) struct ResolutionRecord {
    pub(crate) outcome: Option<String>,
    pub(crate) note: Option<String>,
    pub(crate) reviewer: Option<String>,
}
pub(crate) const RESOLUTION_OUTCOMES: &[&str] = &[
    RESOLUTION_OUTCOME_COMPLETED,
    RESOLUTION_OUTCOME_CANCELED,
    RESOLUTION_OUTCOME_FAILED,
];

pub(crate) fn workflow_states(root: Option<&Yaml>) -> Vec<String> {
    let mut states = Vec::new();
    if let Some(states_yaml) = root.and_then(|root| yaml_mapping_value(root, "states")) {
        match states_yaml {
            Yaml::Array(items) => {
                for item in items {
                    if let Some(state) = yaml_scalar_to_string(item)
                        .or_else(|| yaml_mapping_value(item, "id").and_then(yaml_scalar_to_string))
                    {
                        if !state.trim().is_empty() {
                            states.push(state);
                        }
                    }
                }
            }
            _ => {
                if let Some(state) = yaml_scalar_to_string(states_yaml) {
                    if !state.trim().is_empty() {
                        states.push(state);
                    }
                }
            }
        }
    }
    if states.is_empty() {
        states.extend(DEFAULT_STATES.iter().map(|state| (*state).to_string()));
    }
    states
}

pub(crate) fn state_matches_filter(actual: Option<&str>, requested: &str) -> bool {
    actual == Some(requested)
        || (requested == VALIDATION_STATE && actual == Some(LEGACY_REVIEW_STATE))
        || (requested == LEGACY_REVIEW_STATE && actual == Some(VALIDATION_STATE))
}

pub(crate) fn is_known_or_legacy_state(states: &[String], state: &str) -> bool {
    states.iter().any(|known| known == state)
        || (state == LEGACY_REVIEW_STATE && states.iter().any(|known| known == VALIDATION_STATE))
        || (state == VALIDATION_STATE && states.iter().any(|known| known == LEGACY_REVIEW_STATE))
}

pub(crate) fn display_known_states(states: &[String]) -> String {
    let mut display = states.to_vec();
    if states.iter().any(|state| state == VALIDATION_STATE)
        && !states.iter().any(|state| state == LEGACY_REVIEW_STATE)
    {
        display.push(format!("{LEGACY_REVIEW_STATE} (legacy alias)"));
    } else if states.iter().any(|state| state == LEGACY_REVIEW_STATE)
        && !states.iter().any(|state| state == VALIDATION_STATE)
    {
        display.push(format!("{VALIDATION_STATE} (preferred alias)"));
    }
    display.join(", ")
}

/// Resolution metadata on archived Logs (minimal D47 record). Falls back to
/// legacy completion fields so imported history stays readable.
pub(crate) fn resolution_note(document: &Document) -> Option<&str> {
    document
        .field("resolution.note")
        .or_else(|| document.field("completion.summary"))
        .or_else(|| document.field("completionSummary"))
}

pub(crate) fn resolution_outcome(document: &Document) -> &str {
    document
        .field("resolution.outcome")
        .or_else(|| document.field("completion.outcome"))
        .unwrap_or(RESOLUTION_OUTCOME_COMPLETED)
}

pub(crate) fn resolution_reviewer(document: &Document) -> Option<&str> {
    document
        .field("resolution.reviewer")
        .or_else(|| document.field("completion.reviewer"))
        .or_else(|| document.field("completionReviewer"))
}

pub(crate) fn resolution_files_changed(document: &Document) -> Vec<String> {
    document
        .field("resolution.filesChanged")
        .or_else(|| document.field("completion.filesChanged"))
        .or_else(|| document.field("filesChanged"))
        .map(parse_field_values)
        .unwrap_or_default()
}

/// Recency timestamp for a document: `archivedAt` on protocol 0.3.0 archives,
/// falling back to the legacy `completedAt` retained by historical logs.
/// Blank values are treated as absent.
pub(crate) fn archive_timestamp(document: &Document) -> Option<&str> {
    ["archivedAt", "completedAt"]
        .into_iter()
        .find_map(|field| non_empty_field(document, field))
}

/// Orders documents newest-first by the first non-empty field in `fields`, then
/// by canonical numeric ID. Missing timestamps sort after dated records; when
/// both keys are equal or absent, ascending ID order is the tie-break.
pub(crate) fn compare_recency_desc(a: &Document, b: &Document, fields: &[&str]) -> Ordering {
    let a_key = fields
        .iter()
        .find_map(|field| non_empty_field(a, field))
        .unwrap_or("");
    let b_key = fields
        .iter()
        .find_map(|field| non_empty_field(b, field))
        .unwrap_or("");
    b_key.cmp(a_key).then_with(|| compare_ids(a.id(), b.id()))
}

fn non_empty_field<'a>(document: &'a Document, field: &str) -> Option<&'a str> {
    document
        .field(field)
        .filter(|value| !value.trim().is_empty())
}

fn yaml_scalar_to_string(value: &Yaml) -> Option<String> {
    match value {
        Yaml::String(value) | Yaml::Real(value) => Some(value.clone()),
        Yaml::Integer(value) => Some(value.to_string()),
        Yaml::Boolean(value) => Some(value.to_string()),
        Yaml::Null | Yaml::BadValue | Yaml::Array(_) | Yaml::Hash(_) | Yaml::Alias(_) => None,
    }
}

fn yaml_mapping_value<'a>(root: &'a Yaml, key: &str) -> Option<&'a Yaml> {
    root.as_hash()?.iter().find_map(|(candidate, value)| {
        (yaml_scalar_to_string(candidate).as_deref() == Some(key)).then_some(value)
    })
}
