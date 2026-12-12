//! UI-neutral read projections over resolved documents.
//!
//! These types are the single serialized shape of a Tandem document for every
//! machine consumer. The CLI JSON envelope builds them from one `ReadSnapshot`
//! and owns no second projection.

use serde::Serialize;

use crate::app::queries::ReadSnapshot;
use crate::app::Error;
use crate::project::StoredDocument as Document;
use crate::protocol::accord::{status as accord_status, AccordRecord};
use crate::protocol::document::parse_field_values;
use crate::protocol::hierarchy::{DocumentLocation, ParentRelationship, TaskRole};
use crate::protocol::workflow::{
    resolution_files_changed, resolution_note, resolution_outcome, resolution_reviewer,
};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DocumentSummaryDto {
    pub(crate) id: String,
    #[serde(rename = "type")]
    pub(crate) document_type: String,
    pub(crate) kind: Option<String>,
    pub(crate) role: Option<&'static str>,
    pub(crate) title: String,
    pub(crate) location: &'static str,
    pub(crate) state: Option<String>,
    pub(crate) priority: Option<String>,
    pub(crate) effort: Option<String>,
    pub(crate) assignee: Option<String>,
    pub(crate) parent_id: Option<String>,
    pub(crate) parent_relationship: Option<&'static str>,
    pub(crate) tags: Vec<String>,
    pub(crate) accord_status: Option<String>,
    pub(crate) question_id: Option<String>,
    pub(crate) question_kind: Option<String>,
}

#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DocumentListItemDto {
    pub(crate) id: String,
    #[serde(rename = "type")]
    pub(crate) document_type: String,
    pub(crate) kind: Option<String>,
    pub(crate) title: String,
    pub(crate) location: &'static str,
    pub(crate) state: Option<String>,
    pub(crate) priority: Option<String>,
    pub(crate) effort: Option<String>,
    pub(crate) assignee: Option<String>,
    pub(crate) parent_id: Option<String>,
    pub(crate) tags: Vec<String>,
    pub(crate) references: Vec<String>,
    pub(crate) accord_status: Option<String>,
    pub(crate) blocked_note: Option<String>,
    pub(crate) question: Option<String>,
    pub(crate) question_id: Option<String>,
    pub(crate) question_kind: Option<String>,
    pub(crate) last_answer: Option<LastAnswerDto>,
    pub(crate) archived_at: Option<String>,
    pub(crate) outcome: Option<String>,
    pub(crate) resolution: Option<ResolutionDto>,
    pub(crate) updated_at: Option<String>,
}

/// Cheap per-record projection for list output: every field a display caller
/// needs, with no hierarchy resolution. Full detail comes from `show`.
pub(crate) fn list_item(document: &Document) -> DocumentListItemDto {
    DocumentListItemDto {
        id: document.id().to_string(),
        document_type: document.doc_type().to_string(),
        kind: document.kind().map(str::to_string),
        title: document.title().to_string(),
        location: document.location.as_str(),
        state: document.field("state").map(str::to_string),
        priority: document.field("priority").map(str::to_string),
        effort: document.field("effort").map(str::to_string),
        assignee: document.field("assignee").map(str::to_string),
        parent_id: document.field("parentId").map(str::to_string),
        tags: values(document, "tags"),
        references: values(document, "references"),
        accord_status: accord_status(document).map(str::to_string),
        blocked_note: (accord_status(document) == Some("blocked"))
            .then(|| document.field("accord.note").map(str::to_string))
            .flatten(),
        question: document.field("validation.note").map(str::to_string),
        question_id: current_question_id(document),
        question_kind: current_question_kind(document),
        last_answer: last_answer(document),
        archived_at: document.field("archivedAt").map(str::to_string),
        outcome: document.field("resolution.outcome").map(str::to_string),
        resolution: resolution(document),
        updated_at: document.field("updatedAt").map(str::to_string),
    }
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LastAnswerDto {
    pub(crate) question_id: String,
    pub(crate) action: String,
    pub(crate) note: String,
    pub(crate) assignee: Option<String>,
}

fn current_question_id(document: &Document) -> Option<String> {
    (document.location == DocumentLocation::Board && document.field("state") == Some("validation"))
        .then(|| document.field("validation.questionId").map(str::to_string))
        .flatten()
}

fn current_question_kind(document: &Document) -> Option<String> {
    (document.location == DocumentLocation::Board && document.field("state") == Some("validation"))
        .then(|| {
            document
                .field("validation.questionKind")
                .map(str::to_string)
        })
        .flatten()
}

fn last_answer(document: &Document) -> Option<LastAnswerDto> {
    Some(LastAnswerDto {
        question_id: document.field("lastAnswer.questionId")?.to_string(),
        action: document.field("lastAnswer.action")?.to_string(),
        note: document.field("lastAnswer.note")?.to_string(),
        assignee: document.field("lastAnswer.assignee").map(str::to_string),
    })
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DocumentDetailDto {
    #[serde(flatten)]
    pub(crate) summary: DocumentSummaryDto,
    pub(crate) body: String,
    pub(crate) due_date: Option<String>,
    pub(crate) created_at: Option<String>,
    pub(crate) updated_at: Option<String>,
    pub(crate) completed_at: Option<String>,
    pub(crate) blockers: Vec<String>,
    pub(crate) references: Vec<String>,
    pub(crate) links: Vec<crate::app::links::LinkDto>,
    pub(crate) incoming_links: Vec<crate::app::links::IncomingLinkDto>,
    pub(crate) related_files: Vec<String>,
    pub(crate) parent: Option<Box<DocumentSummaryDto>>,
    pub(crate) children: Vec<ChildRowDto>,
    pub(crate) accord: Option<AccordDto>,
    #[serde(flatten)]
    pub(crate) accord_counts: Option<crate::app::accord::AccordCounts>,
    pub(crate) validation: Option<ValidationDto>,
    pub(crate) last_answer: Option<LastAnswerDto>,
    pub(crate) resolution: Option<ResolutionDto>,
    pub(crate) decision: Option<DecisionDto>,
}

/// One child row: today's child summary plus, when `show --children` asked
/// for it, the record's newest ledger event.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ChildRowDto {
    #[serde(flatten)]
    pub(crate) summary: DocumentSummaryDto,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) last_log: Option<LastLogDto>,
    /// Human-readable state: a board child reports its workflow state, an
    /// archived child the resolution outcome that replaced it.
    #[serde(skip)]
    pub(crate) display_state: String,
}

/// The newest event recorded for one record.
#[derive(Serialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LastLogDto {
    pub(crate) ts: String,
    pub(crate) event: String,
    /// The event's own detail, omitted when it only repeats the record title.
    pub(crate) summary: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AccordDto {
    pub(crate) status: String,
    pub(crate) acceptance: Vec<String>,
    pub(crate) claimed_at: Option<String>,
    pub(crate) delivered_at: Option<String>,
    pub(crate) deliverables: Vec<String>,
    pub(crate) validations: Vec<String>,
    pub(crate) constraints: Vec<String>,
    pub(crate) summary: Option<String>,
    pub(crate) evidence: Vec<String>,
    pub(crate) files_changed: Vec<String>,
    pub(crate) reviewer: Option<String>,
    pub(crate) note: Option<String>,
    pub(crate) reason: Option<String>,
}

impl From<AccordRecord> for AccordDto {
    fn from(record: AccordRecord) -> Self {
        Self {
            status: record.status,
            acceptance: record.acceptance,
            claimed_at: record.claimed_at,
            delivered_at: record.delivered_at,
            deliverables: record.deliverables,
            validations: record.validations,
            constraints: record.constraints,
            summary: record.summary,
            evidence: record.evidence,
            files_changed: record.files_changed,
            reviewer: record.reviewer,
            note: record.note,
            reason: record.reason,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ValidationDto {
    pub(crate) state: String,
    pub(crate) criterion: Option<String>,
    pub(crate) note: Option<String>,
    pub(crate) reviewer: Option<String>,
    pub(crate) requested_at: Option<String>,
}

#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ResolutionDto {
    pub(crate) outcome: String,
    pub(crate) note: Option<String>,
    pub(crate) files_changed: Vec<String>,
    pub(crate) reviewer: Option<String>,
}

/// The one resolution projection shared by `show` and list rows: present only
/// for archived tasks, `null` otherwise.
fn resolution(document: &Document) -> Option<ResolutionDto> {
    (document.location == DocumentLocation::Logs && document.doc_type() == "task").then(|| {
        ResolutionDto {
            outcome: resolution_outcome(document).to_string(),
            note: resolution_note(document).map(str::to_string),
            files_changed: resolution_files_changed(document),
            reviewer: resolution_reviewer(document).map(str::to_string),
        }
    })
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DecisionDto {
    pub(crate) id: String,
    pub(crate) title: String,
    pub(crate) status: Option<String>,
    pub(crate) date: Option<String>,
    pub(crate) deciders: Vec<String>,
    pub(crate) context: Option<String>,
    pub(crate) consequences: Vec<String>,
    pub(crate) alternatives: Vec<String>,
    pub(crate) supersedes: Vec<String>,
    pub(crate) superseded_by: Vec<String>,
    pub(crate) summary: Option<String>,
}

/// Builds the summary projection for one resolved document.
pub(crate) fn summary(
    read: &ReadSnapshot,
    document: &Document,
) -> Result<DocumentSummaryDto, Error> {
    let role = read.snapshot.hierarchy.task_role(document)?;
    let relationship = read.snapshot.hierarchy.relationship(document)?;
    Ok(DocumentSummaryDto {
        id: document.id().to_string(),
        document_type: document.doc_type().to_string(),
        kind: document.kind().map(str::to_string),
        role: role.map(TaskRole::as_str),
        title: document.title().to_string(),
        location: document.location.as_str(),
        state: document.field("state").map(str::to_string),
        priority: document.field("priority").map(str::to_string),
        effort: document.field("effort").map(str::to_string),
        assignee: document.field("assignee").map(str::to_string),
        parent_id: document.field("parentId").map(str::to_string),
        parent_relationship: relationship.map(ParentRelationship::as_str),
        tags: values(document, "tags"),
        accord_status: accord_status(document).map(str::to_string),
        question_id: current_question_id(document),
        question_kind: current_question_kind(document),
    })
}

/// Builds the full record projection for one resolved document.
pub(crate) fn detail(read: &ReadSnapshot, document: &Document) -> Result<DocumentDetailDto, Error> {
    build_detail(read, document, false)
}

/// The `show --children` projection: today's detail, with every child row
/// carrying the record's newest ledger event.
pub(crate) fn detail_with_children(
    read: &ReadSnapshot,
    document: &Document,
) -> Result<DocumentDetailDto, Error> {
    build_detail(read, document, true)
}

fn build_detail(
    read: &ReadSnapshot,
    document: &Document,
    with_child_log: bool,
) -> Result<DocumentDetailDto, Error> {
    let summary = summary(read, document)?;
    let parent = document
        .field("parentId")
        .and_then(|id| read.snapshot.document(id))
        .map(|parent| self::summary(read, &parent))
        .transpose()?;
    let children = read
        .snapshot
        .children(document)?
        .iter()
        .map(|child| child_row(read, child, with_child_log))
        .collect::<Result<Vec<_>, _>>()?;
    let resolution = resolution(document);
    let accord = accord_status(document).map(|_| {
        AccordDto::from(AccordRecord::from_document(
            document,
            document.field("updatedAt").unwrap_or(""),
        ))
    });
    let validation = (document.field("state") == Some("validation")).then(|| ValidationDto {
        state: "validation".to_string(),
        criterion: document.field("validation.criterion").map(str::to_string),
        note: document.field("validation.note").map(str::to_string),
        reviewer: document.field("validation.reviewer").map(str::to_string),
        requested_at: document.field("validation.requestedAt").map(str::to_string),
    });
    let (links, incoming_links) =
        crate::app::links::dtos(&read.snapshot.hierarchy.documents, document.id());
    Ok(DocumentDetailDto {
        summary,
        body: document.body.clone(),
        due_date: document.field("dueDate").map(str::to_string),
        created_at: document.field("createdAt").map(str::to_string),
        updated_at: document.field("updatedAt").map(str::to_string),
        completed_at: document.field("completedAt").map(str::to_string),
        blockers: values(document, "blockers"),
        references: values(document, "references"),
        links,
        incoming_links,
        related_files: values(document, "relatedFiles"),
        parent: parent.map(Box::new),
        children,
        accord,
        accord_counts: (document.doc_type() == "task")
            .then(|| crate::app::accord::counts(&read.events, document.id())),
        validation,
        last_answer: last_answer(document),
        resolution,
        decision: (document.doc_type() == "decision").then(|| decision(document)),
    })
}

/// Child rows in exactly the order `show --json` lists children, each with the
/// record's newest ledger event.
pub(crate) fn children_with_log(
    read: &ReadSnapshot,
    document: &Document,
) -> Result<Vec<ChildRowDto>, Error> {
    read.snapshot
        .children(document)?
        .iter()
        .map(|child| child_row(read, child, true))
        .collect()
}

fn child_row(read: &ReadSnapshot, child: &Document, with_log: bool) -> Result<ChildRowDto, Error> {
    let display_state = if child.location == DocumentLocation::Logs {
        resolution_outcome(child).to_string()
    } else {
        child.field("state").unwrap_or("-").to_string()
    };
    Ok(ChildRowDto {
        summary: summary(read, child)?,
        last_log: with_log
            .then(|| last_log(&read.events, child.id(), child.title()))
            .flatten(),
        display_state,
    })
}

/// Ledger order, oldest first: timestamp, then the actor's append sequence,
/// then the event name as a deterministic tie between actors. The TUI Logs
/// timeline reads events in this same order, so both surfaces read one line.
pub(crate) fn compare_ledger(
    left: (&str, Option<u64>, &str),
    right: (&str, Option<u64>, &str),
) -> std::cmp::Ordering {
    left.0
        .cmp(right.0)
        .then_with(|| left.1.unwrap_or(0).cmp(&right.1.unwrap_or(0)))
        .then_with(|| left.2.cmp(right.2))
}

/// The newest event in the append-only ledger for one record.
pub(crate) fn last_log(
    events: &[crate::project::ProjectEvent],
    id: &str,
    title: &str,
) -> Option<LastLogDto> {
    let newest = events
        .iter()
        .filter(|event| event.id == id)
        .max_by(|left, right| {
            compare_ledger(
                (&left.ts, left.seq, &left.event),
                (&right.ts, right.seq, &right.event),
            )
        })?;
    Some(LastLogDto {
        ts: newest.ts.clone(),
        event: newest.event.clone(),
        summary: event_summary(newest.summary.as_deref(), newest.data.as_ref())
            .filter(|summary| summary != title),
    })
}

/// The detail one ledger event carries for display: its recorded summary, else
/// a value derived from its data, else `None`.
pub(crate) fn event_summary(
    summary: Option<&str>,
    data: Option<&serde_json::Value>,
) -> Option<String> {
    if let Some(summary) = summary {
        return Some(summary.to_string());
    }
    let data = data?;
    if let Some(title) = data.get("title").and_then(serde_json::Value::as_str) {
        return Some(title.to_string());
    }
    if let Some(fields) = data.get("fields").and_then(serde_json::Value::as_array) {
        let fields = fields
            .iter()
            .filter_map(serde_json::Value::as_str)
            .collect::<Vec<_>>()
            .join(", ");
        if !fields.is_empty() {
            return Some(format!("Updated: {fields}"));
        }
    }
    if let Some((from, to)) = data
        .get("from")
        .and_then(serde_json::Value::as_str)
        .zip(data.get("to").and_then(serde_json::Value::as_str))
    {
        return Some(format!("{from} → {to}"));
    }
    if let Some((action, rule_id)) = data
        .get("action")
        .and_then(serde_json::Value::as_str)
        .zip(data.get("ruleId").and_then(serde_json::Value::as_str))
    {
        return Some(format!("{action} {rule_id}"));
    }
    if let Some((link_type, target)) = data
        .get("type")
        .and_then(serde_json::Value::as_str)
        .zip(data.get("target").and_then(serde_json::Value::as_str))
    {
        return Some(format!("{link_type} {target}"));
    }
    data.get("reason")
        .and_then(serde_json::Value::as_str)
        .map(str::to_string)
}

/// Builds the ADR projection for one decision document.
pub(crate) fn decision(document: &Document) -> DecisionDto {
    DecisionDto {
        id: document.id().to_string(),
        title: document.title().to_string(),
        status: document.field("status").map(str::to_string),
        date: document.field("date").map(str::to_string),
        deciders: values(document, "deciders"),
        context: document.field("context").map(str::to_string),
        consequences: values(document, "consequences"),
        alternatives: values(document, "alternatives"),
        supersedes: values(document, "supersedes"),
        superseded_by: values(document, "supersededBy"),
        summary: document
            .body
            .lines()
            .map(str::trim)
            .find(|line| !line.is_empty())
            .map(str::to_string),
    }
}

fn values(document: &Document, key: &str) -> Vec<String> {
    document
        .field(key)
        .map(parse_field_values)
        .unwrap_or_default()
}
