//! Native assignment-definition semantics.
//!
//! An assignment is a normal Task and its direct Subtasks are milestones. This
//! module owns the stable, opaque definition token used by consumers to reject
//! stale scope without treating workflow progress as a definition change.

use super::document::Document;
use super::hierarchy::DocumentLocation;
use super::ids::compare_ids;
use super::workflow::resolution_outcome;

const DEFINITION_FIELDS: &[&str] = &[
    "id",
    "type",
    "kind",
    "title",
    "parentId",
    "relatedFiles",
    "blockers",
    "accord.acceptance",
    "accord.constraints",
    "accord.validation",
];

/// The native meaning of one blocker while deriving assignment dependency
/// status. This is deliberately not persisted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct DependencyResolution {
    pub(crate) status: &'static str,
    pub(crate) clear: bool,
    pub(crate) reason: &'static str,
}

/// Resolve one blocker using native Board/Logs semantics. Every archived
/// outcome unblocks a dependency, matching task completion's existing
/// `unresolved_blockers_in_hierarchy` policy.
pub(crate) fn dependency_resolution(
    document: Option<(&Document, DocumentLocation)>,
) -> DependencyResolution {
    let Some((document, location)) = document else {
        return DependencyResolution {
            status: "missing",
            clear: false,
            reason: "missing blocker",
        };
    };
    if location == DocumentLocation::Board {
        return DependencyResolution {
            status: "active",
            clear: false,
            reason: "active blocker",
        };
    }
    match resolution_outcome(document) {
        "completed" => DependencyResolution {
            status: "completed",
            clear: true,
            reason: "archived blocker: completed",
        },
        "canceled" => DependencyResolution {
            status: "canceled",
            clear: true,
            reason: "archived blocker: canceled",
        },
        "failed" => DependencyResolution {
            status: "failed",
            clear: true,
            reason: "archived blocker: failed",
        },
        _ => DependencyResolution {
            status: "archived",
            clear: true,
            reason: "archived blocker",
        },
    }
}

/// Return an opaque token for the current assignment definition.
///
/// The caller supplies the root and its direct milestones from one coherent
/// hierarchy snapshot. Members are canonically sorted by native ID so progress
/// changes cannot reorder the definition before hashing. Bodies and the
/// explicit definition fields are included. State, Accord status/evidence,
/// assignee, timestamps, resolution, references, tags, and unrelated
/// documents are intentionally excluded.
pub(crate) fn definition_token(documents: &[&Document]) -> String {
    const OFFSET: u64 = 0xcbf29ce484222325;
    const PRIME: u64 = 0x100000001b3;

    fn add(hash: &mut u64, value: &[u8]) {
        for byte in value {
            *hash ^= u64::from(*byte);
            *hash = hash.wrapping_mul(PRIME);
        }
        *hash ^= 0xff;
        *hash = hash.wrapping_mul(PRIME);
    }

    let mut hash = OFFSET;
    add(&mut hash, b"tandem-assignment-definition-v1");
    let mut documents = documents.to_vec();
    documents.sort_by(|left, right| compare_ids(left.id(), right.id()));
    for document in documents {
        add(&mut hash, document.id().as_bytes());
        for field in DEFINITION_FIELDS {
            add(&mut hash, field.as_bytes());
            add(
                &mut hash,
                document.field(field).unwrap_or("<absent>").as_bytes(),
            );
        }
        add(&mut hash, document.body.as_bytes());
    }
    format!("ad1-{hash:016x}")
}
