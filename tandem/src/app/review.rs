//! Exceptional human validation escalation.
use std::collections::BTreeMap;

use crate::app::accord::AccordOptions;
use crate::app::support::{
    current_timestamp, hierarchy_from_project, prepare_event, validate_state,
    validate_task_document_against_hierarchy,
};
use crate::app::Error;
use crate::project::write::{ensure_file_unchanged, read_file_snapshot, HierarchyLock};
use crate::project::{
    patch_accord_content, patch_frontmatter_content, write_atomic, TandemProject,
};
use crate::protocol::accord::{self, AccordRecord};
use crate::protocol::hierarchy::{DocumentLocation, TaskRole};

#[derive(Debug, Default)]
pub(crate) struct ReviewOptions {
    pub(crate) id: String,
    pub(crate) criterion: Option<String>,
    pub(crate) reviewer: Option<String>,
    pub(crate) note: Option<String>,
    pub(crate) kind: Option<String>,
    pub(crate) json: bool,
}

#[derive(Debug)]
pub(crate) struct ReviewOutcome {
    pub(crate) id: String,
    pub(crate) state: String,
    pub(crate) event_name: String,
}

#[derive(Debug)]
pub(crate) struct AnswerOutcome {
    pub(crate) row: crate::app::dto::DocumentListItemDto,
    pub(crate) action: String,
    pub(crate) state: String,
    pub(crate) warnings: Vec<String>,
}

pub(crate) fn answer(
    workspace: &TandemProject,
    id: &str,
    question_id: &str,
    action: &str,
    note: &str,
    actor: &str,
) -> Result<AnswerOutcome, Error> {
    if note.trim().is_empty() {
        return Err(Error::usage("answer requires a nonblank --note <text>"));
    }
    if !["reply", "decline", "accept"].contains(&action) {
        return Err(Error::usage(
            "answer --action must be reply, decline, or accept",
        ));
    }
    let _lock = HierarchyLock::acquire(workspace)?;
    let hierarchy = hierarchy_from_project(workspace)?;
    let doc = hierarchy
        .document(id)
        .filter(|doc| doc.doc_type() == "task")
        .cloned()
        .ok_or_else(|| Error::user(format!("task not found: {id}")))?;
    if doc.location == DocumentLocation::Logs {
        return Err(Error::stale(format!(
            "{id} Review answer is stale or already consumed; no changes were made"
        )));
    }
    if hierarchy.task_role(&doc)? == Some(TaskRole::Subtask) {
        return Err(Error::user(format!(
            "Review answers are only available for root Tasks: {id}"
        )));
    }
    let current = doc.field("validation.questionId");
    if doc.field("lastAnswer.questionId") == Some(question_id)
        || doc.location != DocumentLocation::Board
        || doc.field("state") != Some("validation")
        || current != Some(question_id)
    {
        return Err(Error::stale(format!(
            "{id} Review answer is stale, missing, or already consumed; no changes were made"
        )));
    }
    if action == "accept" && doc.field("validation.questionKind") != Some("look") {
        return Err(Error::user(
            "accept is only valid for a Look Review; no changes were made",
        ));
    }
    validate_task_document_against_hierarchy(workspace, &doc, &hierarchy)?;
    let mut warnings = Vec::new();
    let (content, signature) = read_file_snapshot(workspace, &doc.path)?;
    let now = current_timestamp();
    let receipt = crate::app::dto::LastAnswerDto {
        question_id: question_id.to_string(),
        action: action.to_string(),
        note: note.to_string(),
        assignee: doc.field("assignee").map(str::to_string),
    };
    match action {
        "reply" => {
            validate_state(workspace, "in-progress")?;
            let mut accord = AccordRecord::from_document(&doc, &now);
            crate::app::accord::apply_accord_action(
                &mut accord,
                "rework",
                "rework",
                &AccordOptions {
                    id: doc.id().to_string(),
                    note: Some(note.to_string()),
                    reviewer: Some(actor.to_string()),
                    ..AccordOptions::default()
                },
            );
            let patched = patch_accord_content(&content, &accord)?;
            let mut updates = BTreeMap::from([
                ("state".to_string(), "in-progress".to_string()),
                ("updatedAt".to_string(), now.clone()),
                (
                    "lastAnswer.questionId".to_string(),
                    receipt.question_id.clone(),
                ),
                ("lastAnswer.action".to_string(), receipt.action.clone()),
                ("lastAnswer.note".to_string(), receipt.note.clone()),
            ]);
            let mut removals = vec![
                "validation.questionId",
                "validation.questionKind",
                "validation.state",
                "validation.criterion",
                "validation.note",
                "validation.reviewer",
                "validation.requestedAt",
            ];
            if let Some(assignee) = receipt.assignee.as_ref() {
                updates.insert("lastAnswer.assignee".to_string(), assignee.clone());
            } else {
                removals.push("lastAnswer.assignee");
            }
            let patched = patch_frontmatter_content(&patched, &updates, &removals)?;
            let patched = crate::app::accord::append_feedback_entry(&patched, &now, actor, note)?;
            ensure_file_unchanged(&doc.path, &signature)?;
            let events = prepare_event(
                workspace,
                "validation.rework",
                serde_json::json!({"questionId":question_id,"action":action}),
            )?;
            ensure_file_unchanged(&doc.path, &signature)?;
            write_atomic(&doc.path, &patched)?;
            events.append_for_id(doc.id())?;
        }
        "decline" => {
            crate::app::tasks::cancel_with_lock(
                workspace,
                doc.id(),
                note,
                Some(actor.to_string()),
                Some(receipt.clone()),
                true,
            )?;
        }
        "accept" => {
            let outcome = crate::app::tasks::complete_with_lock(
                workspace,
                crate::app::tasks::CompleteOptions {
                    id: doc.id().to_string(),
                    note: Some(note.to_string()),
                    reviewer: Some(actor.to_string()),
                    review_answer: Some(receipt.clone()),
                    ..Default::default()
                },
                true,
            )?;
            warnings = outcome.warnings;
        }
        _ => unreachable!(),
    }
    let persisted = workspace
        .read_documents()?
        .into_iter()
        .find(|item| item.id() == doc.id())
        .ok_or_else(|| {
            Error::user(format!(
                "answered record disappeared before sync: {}",
                doc.id()
            ))
        })?;
    let row = crate::app::dto::list_item(&persisted);
    drop(_lock);
    Ok(AnswerOutcome {
        row,
        action: action.to_string(),
        state: if action == "reply" {
            "in-progress"
        } else {
            "archived"
        }
        .to_string(),
        warnings,
    })
}

pub(crate) fn transition(
    workspace: &TandemProject,
    action: &str,
    options: ReviewOptions,
) -> Result<ReviewOutcome, Error> {
    if action != "request" {
        return Err(Error::usage(
            "review accepts one escalation action; complete accepts validation",
        ));
    }
    let criterion = options.criterion;
    let note = options
        .note
        .as_deref()
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| Error::usage("review requires --note <text>"))?;
    let _lock = HierarchyLock::acquire(workspace)?;
    let hierarchy = hierarchy_from_project(workspace)?;
    let doc = hierarchy
        .document(&options.id)
        .filter(|doc| doc.location == DocumentLocation::Board)
        .cloned()
        .ok_or_else(|| Error::user(format!("active task not found: {}", options.id)))?;
    if doc.doc_type() != "task" {
        return Err(Error::user(format!(
            "Review failed: {} is not a task",
            doc.id()
        )));
    }
    let role = hierarchy
        .task_role(&doc)?
        .ok_or_else(|| Error::user(format!("Review failed: {} has no task role", doc.id())))?;
    if role == TaskRole::Subtask {
        return Err(Error::user(format!(
            "Review failed: Subtasks cannot be reviewed: {}",
            doc.id()
        )));
    }
    validate_task_document_against_hierarchy(workspace, &doc, &hierarchy)?;
    validate_state(workspace, "validation")?;
    if let Some(criterion) = criterion.as_deref() {
        accord::validate_review_criterion(doc.id(), &accord::acceptance(&doc), criterion)
            .map_err(Error::user)?;
    }
    let (content, signature) = read_file_snapshot(workspace, &doc.path)?;
    let now = current_timestamp();
    let mut updates = BTreeMap::from([
        ("state".to_string(), "validation".to_string()),
        ("validation.note".to_string(), note.to_string()),
        ("validation.requestedAt".to_string(), now.clone()),
        (
            "validation.questionId".to_string(),
            crate::app::support::new_uid(),
        ),
        ("updatedAt".to_string(), now),
    ]);
    if let Some(criterion) = criterion.as_ref() {
        updates.insert("validation.criterion".to_string(), criterion.clone());
    }
    if let Some(kind) = options.kind.as_ref() {
        updates.insert("validation.questionKind".to_string(), kind.clone());
    }
    if let Some(reviewer) = options.reviewer.filter(|value| !value.trim().is_empty()) {
        updates.insert("validation.reviewer".to_string(), reviewer);
    }
    let mut removals = if criterion.is_some() {
        vec!["validation.state", "review"]
    } else {
        vec!["validation.state", "validation.criterion", "review"]
    };
    if options.kind.is_none() {
        removals.push("validation.questionKind");
    }
    let patched = patch_frontmatter_content(&content, &updates, &removals)?;
    ensure_file_unchanged(&doc.path, &signature)?;
    let prepared_events = prepare_event(
        workspace,
        "review.requested",
        serde_json::json!({"criterion": criterion}),
    )?;
    ensure_file_unchanged(&doc.path, &signature)?;
    write_atomic(&doc.path, &patched)?;
    prepared_events.append_for_id(doc.id())?;
    drop(_lock);
    Ok(ReviewOutcome {
        id: doc.id().to_string(),
        state: "validation".to_string(),
        event_name: "review.requested".to_string(),
    })
}
