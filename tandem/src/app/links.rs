//! Typed link operations: add, remove, read projections, and list filtering.
//!
//! Link meaning (vocabulary, inverses, validation) is owned by
//! [`crate::protocol::links`]; this module coordinates it with project I/O.

use std::collections::{BTreeMap, HashMap};

use serde::Serialize;

use crate::app::support::{current_timestamp, prepare_event, require_nonempty};
use crate::app::Error;
use crate::project::frontmatter::patch_links_content;
use crate::project::write::{ensure_file_unchanged, read_file_snapshot, HierarchyLock};
use crate::project::{
    patch_frontmatter_content, write_atomic, ProjectHierarchy, StoredDocument as Document,
    TandemProject,
};
use crate::protocol::event::{TASK_LINKED, TASK_UNLINKED};
use crate::protocol::hierarchy::DocumentLocation;
use crate::protocol::links::{self, Link};

#[derive(Debug)]
pub(crate) struct LinkOutcome {
    pub(crate) id: String,
    pub(crate) link_type: String,
    pub(crate) target: String,
    /// False when the request was already satisfied and nothing was written.
    pub(crate) changed: bool,
}

/// Adds `<id> <link_type> <target>` to an active Task.
pub(crate) fn add(
    project: &TandemProject,
    id: &str,
    link_type: &str,
    target: &str,
) -> Result<LinkOutcome, Error> {
    let (link_type, target) = require_inputs(link_type, target)?;
    let _lock = HierarchyLock::acquire(project)?;
    let hierarchy = crate::app::support::hierarchy_from_project(project)?;
    let source = active_task(&hierarchy, id)?;
    let mut stored = stored_links(source)?;
    validate_target(&hierarchy, source, link_type, target)?;
    let changed = links::insert(&mut stored, link_type, target);
    if changed {
        write_links(project, source, &stored, TASK_LINKED, link_type, target)?;
    }
    Ok(LinkOutcome {
        id: source.id().to_string(),
        link_type: link_type.to_string(),
        target: target.to_string(),
        changed,
    })
}

/// Removes a stored link from an active Task. A link that is not stored is an
/// error; the target need not still resolve.
pub(crate) fn remove(
    project: &TandemProject,
    id: &str,
    link_type: &str,
    target: &str,
) -> Result<LinkOutcome, Error> {
    let (link_type, target) = require_inputs(link_type, target)?;
    let _lock = HierarchyLock::acquire(project)?;
    let hierarchy = crate::app::support::hierarchy_from_project(project)?;
    let source = active_task(&hierarchy, id)?;
    let mut stored = stored_links(source)?;
    if !links::remove(&mut stored, link_type, target) {
        return Err(Error::user(format!(
            "Validation failed: {} has no {link_type} link to {target}",
            source.id()
        )));
    }
    write_links(project, source, &stored, TASK_UNLINKED, link_type, target)?;
    Ok(LinkOutcome {
        id: source.id().to_string(),
        link_type: link_type.to_string(),
        target: target.to_string(),
        changed: true,
    })
}

/// The source's stored links plus `fixed-by <target>`, validated exactly like
/// `add`. `complete --fixed-by` writes the result with the archive.
pub(crate) fn with_fixed_by(
    hierarchy: &ProjectHierarchy,
    source: &Document,
    target: &str,
) -> Result<Vec<Link>, Error> {
    let (_, target) = require_inputs(links::FIXED_BY, target)?;
    let mut stored = stored_links(source)?;
    validate_target(hierarchy, source, links::FIXED_BY, target)?;
    links::insert(&mut stored, links::FIXED_BY, target);
    Ok(stored)
}

fn require_inputs<'a>(link_type: &'a str, target: &'a str) -> Result<(&'a str, &'a str), Error> {
    let link_type = require_nonempty(Some(link_type), "link type must not be empty")?;
    let target = require_nonempty(Some(target), "link target must not be empty")?;
    links::validate_link_type(link_type)
        .map_err(|message| Error::user(format!("Validation failed: {message}")))?;
    Ok((link_type, target))
}

fn active_task<'a>(hierarchy: &'a ProjectHierarchy, id: &str) -> Result<&'a Document, Error> {
    let document = hierarchy
        .document(id)
        .ok_or_else(|| Error::user(format!("document not found: {id}")))?;
    if document.doc_type() != "task" || document.location != DocumentLocation::Board {
        return Err(Error::user(format!(
            "Validation failed: only active tasks own links: {id} is {}",
            if document.location == DocumentLocation::Logs {
                "archived".to_string()
            } else {
                format!("type {}", document.doc_type())
            }
        )));
    }
    Ok(document)
}

/// The stored links of a source. Rewriting the block would drop a link type
/// outside the vocabulary, so such a record is refused instead.
fn stored_links(source: &Document) -> Result<Vec<Link>, Error> {
    if let Some(unknown) = links::unknown_link_types(source).first() {
        return Err(Error::user(format!(
            "Validation failed: {} has unknown link type {unknown}; remove it from the record by hand before editing links",
            source.id()
        )));
    }
    Ok(links::outgoing(source))
}

fn validate_target(
    hierarchy: &ProjectHierarchy,
    source: &Document,
    link_type: &str,
    target: &str,
) -> Result<(), Error> {
    let target_document = hierarchy.document(target).ok_or_else(|| {
        Error::user(format!(
            "Validation failed: link target not found: {target}"
        ))
    })?;
    links::validate_link(
        link_type,
        source,
        target_document,
        target_document.location == DocumentLocation::Logs,
    )
    .map_err(|message| Error::user(format!("Validation failed: {message}")))
}

fn write_links(
    project: &TandemProject,
    source: &Document,
    stored: &[Link],
    event: &str,
    link_type: &str,
    target: &str,
) -> Result<(), Error> {
    let (content, signature) = read_file_snapshot(project, &source.path)?;
    let patched = patch_links_content(&content, stored)?;
    let mut updates = BTreeMap::new();
    updates.insert("updatedAt".to_string(), current_timestamp());
    let patched = patch_frontmatter_content(&patched, &updates, &[])?;
    ensure_file_unchanged(&source.path, &signature)?;
    let prepared_events = prepare_event(
        project,
        event,
        serde_json::json!({"type": link_type, "target": target}),
    )?;
    ensure_file_unchanged(&source.path, &signature)?;
    write_atomic(&source.path, &patched)?;
    prepared_events.append_for_id(source.id())?;
    Ok(())
}

/// One stored outgoing link with the target's identity.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LinkDto {
    #[serde(rename = "type")]
    pub(crate) link_type: String,
    pub(crate) target: String,
    pub(crate) title: Option<String>,
    pub(crate) location: Option<&'static str>,
}

/// One derived incoming link, labelled with the inverse type.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct IncomingLinkDto {
    #[serde(rename = "type")]
    pub(crate) link_type: String,
    pub(crate) source: String,
    pub(crate) title: Option<String>,
    pub(crate) location: Option<&'static str>,
}

fn index(documents: &HashMap<String, Document>) -> HashMap<String, Vec<links::LinkView>> {
    links::index(documents.values().map(|document| &**document))
}

/// Outgoing and incoming link projections for one record.
pub(crate) fn dtos(
    documents: &HashMap<String, Document>,
    id: &str,
) -> (Vec<LinkDto>, Vec<IncomingLinkDto>) {
    let identity = |other: &str| {
        let document = documents.get(other);
        (
            document.map(|document| document.title().to_string()),
            document.map(|document| document.location.as_str()),
        )
    };
    let mut outgoing = Vec::new();
    let mut incoming = Vec::new();
    for view in index(documents).remove(id).unwrap_or_default() {
        let (title, location) = identity(&view.other);
        if view.incoming {
            incoming.push(IncomingLinkDto {
                link_type: view.label,
                source: view.other,
                title,
                location,
            });
        } else {
            outgoing.push(LinkDto {
                link_type: view.label,
                target: view.other,
                title,
                location,
            });
        }
    }
    (outgoing, incoming)
}

/// Human `show` lines for a record's links; empty when it has none.
pub(crate) fn text_lines(outgoing: &[LinkDto], incoming: &[IncomingLinkDto]) -> Vec<String> {
    let line = |label: &str, other: &str, title: &Option<String>, location: Option<&str>| {
        let mut line = format!("  {label} {other}");
        if let Some(title) = title {
            line.push_str(&format!(" - {title}"));
        }
        match location {
            Some("logs") => line.push_str(" [archived]"),
            None => line.push_str(" [missing]"),
            Some(_) => {}
        }
        line
    };
    let mut lines = Vec::new();
    if !outgoing.is_empty() || !incoming.is_empty() {
        lines.push("Links:".to_string());
    }
    for link in outgoing {
        lines.push(line(
            &link.link_type,
            &link.target,
            &link.title,
            link.location,
        ));
    }
    for link in incoming {
        lines.push(line(
            &link.link_type,
            &link.source,
            &link.title,
            link.location,
        ));
    }
    lines
}

/// Keeps documents with a link (outgoing or derived incoming) whose label is
/// `label` and whose other end is `linked_to`; an absent criterion matches any.
/// `all` is the whole workspace so links stored on out-of-scope records count.
pub(crate) fn filter_documents(
    documents: Vec<Document>,
    all: &[Document],
    label: Option<&str>,
    linked_to: Option<&str>,
) -> Result<Vec<Document>, Error> {
    if let Some(label) = label {
        links::validate_link_label(label)
            .map_err(|message| Error::user(format!("Validation failed: {message}")))?;
    }
    if label.is_none() && linked_to.is_none() {
        return Ok(documents);
    }
    let views = links::index(all.iter().map(|document| &**document));
    Ok(documents
        .into_iter()
        .filter(|document| {
            views.get(document.id()).is_some_and(|views| {
                views.iter().any(|view| {
                    label.is_none_or(|label| view.label == label)
                        && linked_to.is_none_or(|other| view.other == other)
                })
            })
        })
        .collect())
}
