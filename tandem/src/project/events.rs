//! Concrete per-actor event-ledger operations.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

use uuid::Uuid;

use crate::project::{display_path, extract_json_string, extract_json_u64, TandemProject};
use crate::protocol::event::{self, CanonicalEventEnvelope};
use crate::CliError;

/// A validated event payload whose final record ID may not be known yet.
#[derive(Debug)]
pub(crate) struct EventSpec {
    event_name: String,
    data: serde_json::Value,
    timestamp: String,
}

impl EventSpec {
    pub(crate) fn new(
        event_name: impl Into<String>,
        data: serde_json::Value,
        timestamp: impl Into<String>,
    ) -> Result<Self, CliError> {
        let event_name = event_name.into();
        if !event::is_known_name(&event_name) {
            return Err(CliError::user(format!(
                "Event append failure: unknown event `{event_name}`"
            )));
        }
        if !data.is_object() {
            return Err(CliError::user(
                "Event append failure: structured event data must be a JSON object",
            ));
        }
        Ok(Self {
            event_name,
            data,
            timestamp: timestamp.into(),
        })
    }
}

/// A per-actor ledger lock and contiguous sequence reservation held across an
/// app mutation and its event append. IDs are bound only after the mutation
/// when their authoritative allocator returns them.
pub(crate) struct PreparedEvents {
    file: fs::File,
    path: PathBuf,
    actor: String,
    events: Vec<(EventSpec, u64)>,
}

impl PreparedEvents {
    /// Append all prepared events in order for the affected record.
    pub(crate) fn append_for_id(self, id: &str) -> Result<(), CliError> {
        for (spec, seq) in self.events {
            let line = canonical_json_line(CanonicalEventEnvelope {
                ts: &spec.timestamp,
                event: &spec.event_name,
                id,
                actor: &self.actor,
                seq,
                data: &spec.data,
            });
            (&self.file)
                .write_all(line.as_bytes())
                .and_then(|_| self.file.sync_data())
                .map_err(|error| {
                    CliError::user(format!(
                        "Event append failure: could not append `{}` for `{id}` to {}: {error}. The file mutation may already be on disk; inspect the workspace and append a repair event if needed.",
                        spec.event_name,
                        display_path(&self.path)
                    ))
                })?;
        }
        let _ = self.file.unlock();
        Ok(())
    }
}

/// Validate actor identity and ledger state, then hold the actor ledger lock
/// until the prepared events are appended or the guard is dropped.
pub(crate) fn prepare_events(
    project: &TandemProject,
    specs: Vec<EventSpec>,
) -> Result<PreparedEvents, CliError> {
    if specs.is_empty() {
        return Err(CliError::user("Event append failure: no events to prepare"));
    }
    let actor = actor_id(project)?;
    prepare_events_for_actor(project, specs, actor)
}

fn prepare_events_for_actor(
    project: &TandemProject,
    specs: Vec<EventSpec>,
    actor: String,
) -> Result<PreparedEvents, CliError> {
    let first_name = &specs[0].event_name;
    let path = project.actor_events_path(&actor);
    fs::create_dir_all(project.events_dir())?;
    let file = OpenOptions::new()
        .read(true)
        .append(true)
        .create(true)
        .open(&path)
        .map_err(|error| append_error(&path, first_name, "<preflight>", error))?;
    file.lock()
        .map_err(|error| append_error(&path, first_name, "<preflight>", error))?;

    let content = fs::read_to_string(&path)
        .map_err(|error| append_error(&path, first_name, "<preflight>", error))?;
    let next_seq = next_sequence(&content, &actor)?;
    let events = specs
        .into_iter()
        .enumerate()
        .map(|(offset, spec)| {
            let offset = u64::try_from(offset).map_err(|_| {
                CliError::user(format!(
                    "Event append failure: sequence overflow for actor `{actor}`"
                ))
            })?;
            let seq = next_seq.checked_add(offset).ok_or_else(|| {
                CliError::user(format!(
                    "Event append failure: sequence overflow for actor `{actor}`"
                ))
            })?;
            Ok((spec, seq))
        })
        .collect::<Result<Vec<_>, CliError>>()?;
    Ok(PreparedEvents {
        file,
        path,
        actor,
        events,
    })
}

pub(crate) fn actor_id(project: &TandemProject) -> Result<String, CliError> {
    persisted_actor_id(project)
}

/// Location of this checkout's actor identity: the checkout's own Git
/// directory for a Git-backed board (never inside the synced board), or
/// `.tandem/actor-id` for a board outside Git.
pub(crate) fn actor_id_path(project: &TandemProject) -> PathBuf {
    match project.git() {
        Some(git) => git.git_dir.join("tandem-actor-id"),
        None => project.data_dir().join("actor-id"),
    }
}

fn persisted_actor_id(project: &TandemProject) -> Result<String, CliError> {
    let path = actor_id_path(project);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| identity_error(&path, error))?;
    }
    match fs::read_to_string(&path) {
        Ok(content) => parse_persisted_actor_id(&path, &content),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            let generated = Uuid::new_v4().hyphenated().to_string();
            let created = crate::project::write::write_new_atomic(&path, &format!("{generated}\n"))
                .map_err(|error| {
                    CliError::user(format!(
                        "Event actor identity failure: could not atomically persist {}: {}",
                        display_path(&path),
                        error.message
                    ))
                })?;
            if created {
                Ok(generated)
            } else {
                let content =
                    fs::read_to_string(&path).map_err(|error| identity_error(&path, error))?;
                parse_persisted_actor_id(&path, &content)
            }
        }
        Err(error) => Err(identity_error(&path, error)),
    }
}

fn parse_persisted_actor_id(path: &Path, content: &str) -> Result<String, CliError> {
    let candidate = content.strip_suffix('\n').unwrap_or(content);
    let candidate = candidate.strip_suffix('\r').unwrap_or(candidate);
    let valid = !candidate.contains(['\n', '\r'])
        && Uuid::parse_str(candidate).is_ok_and(|uuid| uuid.hyphenated().to_string() == candidate);
    if valid {
        Ok(candidate.to_string())
    } else {
        Err(CliError::user(format!(
            "Event actor identity failure: {} must contain one canonical lowercase hyphenated UUID",
            display_path(path)
        )))
    }
}

fn identity_error(path: &Path, error: std::io::Error) -> CliError {
    CliError::user(format!(
        "Event actor identity failure: could not read or write {}: {error}",
        display_path(path)
    ))
}

pub(crate) fn is_safe_actor_id(actor: &str) -> bool {
    !actor.is_empty()
        && actor != "."
        && actor != ".."
        && actor
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'.'))
}

fn next_sequence(content: &str, actor: &str) -> Result<u64, CliError> {
    let mut max = 0u64;
    for line in content.lines().filter(|line| !line.trim().is_empty()) {
        let line_actor = extract_json_string(line, "actor").ok_or_else(|| {
            CliError::user(format!(
                "Event append failure: malformed canonical event in {actor}.jsonl; repair the actor log before appending"
            ))
        })?;
        if line_actor != actor {
            return Err(CliError::user(format!(
                "Event append failure: actor log {actor}.jsonl contains an event owned by `{line_actor}`"
            )));
        }
        let seq = extract_json_u64(line, "seq").ok_or_else(|| {
            CliError::user(format!(
                "Event append failure: malformed canonical event sequence in {actor}.jsonl; repair the actor log before appending"
            ))
        })?;
        if seq <= max {
            return Err(CliError::user(format!(
                "Event append failure: non-monotonic sequence in {actor}.jsonl; repair the actor log before appending"
            )));
        }
        max = seq;
    }
    max.checked_add(1).ok_or_else(|| {
        CliError::user(format!(
            "Event append failure: sequence overflow for actor `{actor}`"
        ))
    })
}

fn canonical_json_line(event: CanonicalEventEnvelope<'_>) -> String {
    debug_assert_eq!(CanonicalEventEnvelope::required_fields().len(), 6);
    format!(
        "{{\"ts\":{},\"event\":{},\"id\":{},\"actor\":{},\"seq\":{},\"data\":{}}}\n",
        json_string(event.ts),
        json_string(event.event),
        json_string(event.id),
        json_string(event.actor),
        event.seq,
        event.data,
    )
}

fn append_error(
    path: &std::path::Path,
    event_name: &str,
    id: &str,
    error: std::io::Error,
) -> CliError {
    CliError::user(format!(
        "Event append failure: could not open {} while recording `{event_name}` for `{id}`: {error}. The file mutation may already be on disk; inspect the workspace and append a repair event if needed.",
        display_path(path)
    ))
}

fn json_string(value: &str) -> String {
    let mut output = String::from("\"");
    for ch in value.chars() {
        match ch {
            '\"' => output.push_str("\\\""),
            '\\' => output.push_str("\\\\"),
            '\n' => output.push_str("\\n"),
            '\r' => output.push_str("\\r"),
            '\t' => output.push_str("\\t"),
            '\u{08}' => output.push_str("\\b"),
            '\u{0c}' => output.push_str("\\f"),
            ch if ch.is_control() => output.push_str(&format!("\\u{:04x}", ch as u32)),
            ch => output.push(ch),
        }
    }
    output.push('\"');
    output
}
