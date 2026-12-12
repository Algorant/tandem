//! Canonical event names and minimal audit-envelope shape.
//!
//! Project code owns actor-log discovery, sequence allocation, and JSONL
//! append. This module only defines what an event means.

/// Required per-actor audit fields. Project code supplies the actor and
/// per-actor sequence after resolving its concrete event log.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct CanonicalEventEnvelope<'a> {
    pub(crate) ts: &'a str,
    pub(crate) event: &'a str,
    pub(crate) id: &'a str,
    pub(crate) actor: &'a str,
    pub(crate) seq: u64,
    pub(crate) data: &'a serde_json::Value,
}

impl CanonicalEventEnvelope<'_> {
    pub(crate) fn required_fields() -> [&'static str; 6] {
        ["ts", "event", "id", "actor", "seq", "data"]
    }
}

pub(crate) const TASK_CREATED: &str = "task.created";
pub(crate) const TASK_MOVED: &str = "task.moved";
pub(crate) const TASK_UPDATED: &str = "task.updated";
pub(crate) const TASK_COMPLETED: &str = "task.completed";
pub(crate) const TASK_CANCELED: &str = "task.canceled";
pub(crate) const TASK_LINKED: &str = "task.linked";
pub(crate) const TASK_UNLINKED: &str = "task.unlinked";
pub(crate) const DECISION_CREATED: &str = "decision.created";
pub(crate) const DECISION_UPDATED: &str = "decision.updated";
pub(crate) const RULES_UPDATED: &str = "rules.updated";

pub(crate) fn is_known_name(name: &str) -> bool {
    matches!(
        name,
        TASK_CREATED
            | TASK_MOVED
            | TASK_UPDATED
            | TASK_COMPLETED
            | TASK_CANCELED
            | TASK_LINKED
            | TASK_UNLINKED
            | DECISION_CREATED
            | DECISION_UPDATED
            | RULES_UPDATED
            | "accord.claimed"
            | "accord.delivered"
            | "accord.accepted"
            | "accord.rework"
            | "accord.blocked"
            | "accord.resumed"
            | "accord.released"
            | "accord.failed"
            | "validation.accepted"
            | "validation.rework"
            | "review.requested"
            | "review.accepted"
            | "review.changes_requested"
            | "review.rejected"
    )
}
