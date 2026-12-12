//! Typed links between records.
//!
//! See the normative [typed links specification](../../../protocol/links.md).
//! A link is stored on its source Task as `links.<type>: [target-id, ...]`;
//! only the outgoing side is stored and the inverse is derived here.

use std::collections::HashMap;

use crate::protocol::document::Document;
use crate::protocol::workflow::{resolution_outcome, RESOLUTION_OUTCOME_COMPLETED};

pub(crate) const LINKS_FIELD: &str = "links";
pub(crate) const FIXED_BY: &str = "fixed-by";

/// Stored link types with the label their derived inverse is shown under.
const LINK_TYPES: &[(&str, &str)] = &[
    ("relates-to", "relates-to"),
    ("duplicates", "duplicated-by"),
    (FIXED_BY, "fixes"),
    ("fixes", FIXED_BY),
    ("supersedes", "superseded-by"),
];

/// Stored types in vocabulary order.
pub(crate) fn link_types() -> impl Iterator<Item = &'static str> {
    LINK_TYPES.iter().map(|(link_type, _)| *link_type)
}

/// The label under which the target sees a link of `link_type`.
pub(crate) fn inverse(link_type: &str) -> Option<&'static str> {
    LINK_TYPES
        .iter()
        .find(|(candidate, _)| *candidate == link_type)
        .map(|(_, inverse)| *inverse)
}

/// Validates a stored link type against the fixed vocabulary.
pub(crate) fn validate_link_type(link_type: &str) -> Result<(), String> {
    if inverse(link_type).is_some() {
        Ok(())
    } else {
        Err(format!(
            "invalid link type `{link_type}`; expected one of: {}",
            link_types().collect::<Vec<_>>().join(", ")
        ))
    }
}

/// Validates a link-view filter label: a stored type or a derived inverse.
pub(crate) fn validate_link_label(label: &str) -> Result<(), String> {
    if LINK_TYPES
        .iter()
        .any(|(link_type, inverse)| *link_type == label || *inverse == label)
    {
        return Ok(());
    }
    let mut labels = Vec::new();
    for (link_type, inverse) in LINK_TYPES {
        for label in [*link_type, *inverse] {
            if !labels.contains(&label) {
                labels.push(label);
            }
        }
    }
    Err(format!(
        "invalid link type `{label}`; expected one of: {}",
        labels.join(", ")
    ))
}

/// One stored outgoing link.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Link {
    pub(crate) link_type: String,
    pub(crate) target: String,
}

/// Outgoing links as stored, in vocabulary order. Unknown types are ignored
/// here and reported by [`unknown_link_types`].
pub(crate) fn outgoing(document: &Document) -> Vec<Link> {
    let mut links = Vec::new();
    for link_type in link_types() {
        for target in document.values(&format!("{LINKS_FIELD}.{link_type}")) {
            links.push(Link {
                link_type: link_type.to_string(),
                target,
            });
        }
    }
    links
}

/// Stored link types that are not in the vocabulary.
pub(crate) fn unknown_link_types(document: &Document) -> Vec<String> {
    let prefix = format!("{LINKS_FIELD}.");
    let mut unknown = document
        .fields
        .keys()
        .filter_map(|key| key.strip_prefix(&prefix))
        .map(|rest| rest.split('.').next().unwrap_or(rest).to_string())
        .filter(|link_type| inverse(link_type).is_none())
        .collect::<Vec<_>>();
    unknown.sort();
    unknown.dedup();
    unknown
}

/// One link as seen from a record: its own link or a derived incoming one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct LinkView {
    /// The label from this record's side (the inverse for an incoming link).
    pub(crate) label: String,
    /// The record on the other end.
    pub(crate) other: String,
    pub(crate) incoming: bool,
}

/// Every record's links, keyed by record ID: its stored outgoing links first,
/// then the derived inverse of every link stored on another document that
/// targets it.
pub(crate) fn index<'a>(
    documents: impl IntoIterator<Item = &'a Document>,
) -> HashMap<String, Vec<LinkView>> {
    let mut views: HashMap<String, Vec<LinkView>> = HashMap::new();
    for document in documents {
        for link in outgoing(document) {
            views
                .entry(link.target.clone())
                .or_default()
                .push(LinkView {
                    label: inverse(&link.link_type)
                        .expect("outgoing links use known types")
                        .to_string(),
                    other: document.id().to_string(),
                    incoming: true,
                });
            views
                .entry(document.id().to_string())
                .or_default()
                .push(LinkView {
                    label: link.link_type,
                    other: link.target,
                    incoming: false,
                });
        }
    }
    for entries in views.values_mut() {
        entries.sort_by_key(|entry| entry.incoming);
    }
    views
}

/// Checks a prospective link against its resolved source and target.
pub(crate) fn validate_link(
    link_type: &str,
    source: &Document,
    target: &Document,
    target_archived: bool,
) -> Result<(), String> {
    validate_link_type(link_type)?;
    if source.id() == target.id() {
        return Err(format!("{} cannot link to itself", source.id()));
    }
    if !target.is_first_class_type() {
        return Err(format!(
            "link target {} is type {}; only task and decision documents can be linked",
            target.id(),
            target.doc_type()
        ));
    }
    if link_type == FIXED_BY && target_archived {
        let outcome = resolution_outcome(target);
        if outcome != RESOLUTION_OUTCOME_COMPLETED {
            return Err(format!(
                "{} is archived with outcome {outcome}; only a completed record can fix {}",
                target.id(),
                source.id()
            ));
        }
    }
    Ok(())
}

/// Warnings for an active Board record's stored links.
pub(crate) fn diagnostics(
    document: &Document,
    target_exists: impl Fn(&str) -> bool,
) -> Vec<String> {
    let mut warnings = unknown_link_types(document)
        .into_iter()
        .map(|link_type| format!("{} has unknown link type {link_type}.", document.id()))
        .collect::<Vec<_>>();
    for link in outgoing(document) {
        if !target_exists(&link.target) {
            warnings.push(format!(
                "{} links missing target {} ({}).",
                document.id(),
                link.target,
                link.link_type
            ));
        }
    }
    warnings
}

/// Applies an add to a type-keyed link set, returning whether it changed.
pub(crate) fn insert(links: &mut Vec<Link>, link_type: &str, target: &str) -> bool {
    if links
        .iter()
        .any(|link| link.link_type == link_type && link.target == target)
    {
        return false;
    }
    links.push(Link {
        link_type: link_type.to_string(),
        target: target.to_string(),
    });
    true
}

/// Applies a removal to a link set, returning whether anything was removed.
pub(crate) fn remove(links: &mut Vec<Link>, link_type: &str, target: &str) -> bool {
    let before = links.len();
    links.retain(|link| !(link.link_type == link_type && link.target == target));
    links.len() != before
}

/// Targets of one link type as the field value list, for rendering.
pub(crate) fn targets_of<'a>(links: &'a [Link], link_type: &str) -> Vec<&'a str> {
    links
        .iter()
        .filter(|link| link.link_type == link_type)
        .map(|link| link.target.as_str())
        .collect()
}
