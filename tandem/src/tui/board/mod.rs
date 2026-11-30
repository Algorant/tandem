//! Board state, canonical hierarchy-backed projection, row rendering helpers, and details.

use super::text::{markdownish_line, markdownish_lines};
use super::*;

mod render;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum BoardArrangement {
    State,
    Epic,
}

impl BoardArrangement {
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::State => "State",
            Self::Epic => "Epic",
        }
    }

    pub(super) fn toggled(self) -> Self {
        match self {
            Self::State => Self::Epic,
            Self::Epic => Self::State,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum BoardSort {
    #[default]
    IdAsc,
    IdDesc,
    CreatedDesc,
    UpdatedDesc,
    PriorityDesc,
}

impl BoardSort {
    pub(super) fn next(self) -> Self {
        match self {
            Self::IdAsc => Self::IdDesc,
            Self::IdDesc => Self::CreatedDesc,
            Self::CreatedDesc => Self::UpdatedDesc,
            Self::UpdatedDesc => Self::PriorityDesc,
            Self::PriorityDesc => Self::IdAsc,
        }
    }

    pub(super) fn label(self) -> &'static str {
        match self {
            Self::IdAsc => "ID ascending",
            Self::IdDesc => "ID descending",
            Self::CreatedDesc => "Newest created",
            Self::UpdatedDesc => "Recently updated",
            Self::PriorityDesc => "Priority",
        }
    }

    pub(super) fn footer_label(self) -> &'static str {
        match self {
            Self::IdAsc => "ID asc",
            Self::IdDesc => "ID desc",
            Self::CreatedDesc => "Created ↓",
            Self::UpdatedDesc => "Updated ↓",
            Self::PriorityDesc => "Priority",
        }
    }

    pub(super) fn compare(self, a: &Document, b: &Document) -> std::cmp::Ordering {
        let id = || crate::protocol::ids::compare_ids(a.id(), b.id());
        match self {
            Self::IdAsc => id(),
            Self::IdDesc => id().reverse(),
            Self::CreatedDesc | Self::UpdatedDesc => {
                let field = if self == Self::CreatedDesc {
                    "createdAt"
                } else {
                    "updatedAt"
                };
                match (a.field(field), b.field(field)) {
                    (Some(a), Some(b)) if !a.is_empty() && !b.is_empty() => b.cmp(a).then_with(id),
                    _ => id(),
                }
            }
            Self::PriorityDesc => {
                let rank = |doc: &Document| match doc.field("priority").unwrap_or("") {
                    "critical" => 0,
                    "high" => 1,
                    "medium" => 2,
                    "low" => 3,
                    _ => 4,
                };
                rank(a).cmp(&rank(b)).then_with(id)
            }
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct BoardFilters {
    pub(super) kind: Option<String>,
    pub(super) tag: Option<String>,
    pub(super) priority: Option<String>,
    pub(super) delivered_untriaged: bool,
    /// Tags whose tasks the Board hides, from the workspace's saved Board view.
    pub(super) hidden_tags: Vec<String>,
}

impl BoardFilters {
    pub(super) fn is_active(&self) -> bool {
        self.kind.is_some()
            || self.tag.is_some()
            || self.priority.is_some()
            || self.delivered_untriaged
            || !self.hidden_tags.is_empty()
    }

    pub(super) fn hidden_tags_label(&self) -> String {
        let tags = self
            .hidden_tags
            .iter()
            .map(|tag| format!("#{tag}"))
            .collect::<Vec<_>>();
        format!("hiding {}", tags.join(", "))
    }

    pub(super) fn summary(&self) -> String {
        let mut parts = Vec::new();
        if let Some(kind) = self.kind.as_deref() {
            parts.push(format!("kind {kind}"));
        }
        if let Some(tag) = self.tag.as_deref() {
            parts.push(format!("#{}", tag));
        }
        if let Some(priority) = self.priority.as_deref() {
            parts.push(format!("priority {}", priority));
        }
        if self.delivered_untriaged {
            parts.push("delivered · untriaged".to_string());
        }
        if !self.hidden_tags.is_empty() {
            parts.push(self.hidden_tags_label());
        }
        if parts.is_empty() {
            "no Board filters".to_string()
        } else {
            format!("filter {}", parts.join(" · "))
        }
    }
}

#[derive(Debug, Clone, Default)]
pub(super) struct TuiHierarchySnapshot {
    pub(super) index: Option<HierarchyIndex>,
    pub(super) errors: Vec<String>,
}

impl TuiHierarchySnapshot {
    pub(super) fn from_documents(active_docs: &[Document], completed_logs: &[Document]) -> Self {
        match hierarchy_index_for(active_docs, completed_logs) {
            Ok(index) => Self {
                errors: index.task_hierarchy_errors(),
                index: Some(index),
            },
            Err(error) => Self {
                index: None,
                errors: vec![error.message],
            },
        }
    }

    pub(super) fn valid_index(&self) -> Option<&HierarchyIndex> {
        self.errors
            .is_empty()
            .then_some(self.index.as_ref())
            .flatten()
    }
}

/// One Board tab: ALL or one workflow state. Every tab has the same body,
/// split into `BoardSection`s and filtered to the tab's state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum BoardView {
    All,
    State(String),
}

impl BoardView {
    pub(super) fn label(&self) -> String {
        match self {
            Self::All => "ALL".to_string(),
            Self::State(state) => display_state_label(state),
        }
    }

    /// Whether `doc` belongs to this view, before Board filters.
    pub(super) fn includes(&self, doc: &Document) -> bool {
        match self {
            Self::All => true,
            Self::State(state) => document_state_label(doc) == state.as_str(),
        }
    }
}

/// Tab order: ALL, then each workflow state.
pub(super) fn board_views(states: &[String]) -> Vec<BoardView> {
    std::iter::once(BoardView::All)
        .chain(states.iter().cloned().map(BoardView::State))
        .collect()
}

/// A kind section of a Board tab, in display order. Classification reads the
/// `kind` field only; tags never decide a section. Standard holds every Task
/// without a research or papercut kind, Epics included.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum BoardSection {
    Standard,
    Research,
    Papercuts,
}

impl BoardSection {
    pub(super) const ALL: [Self; 3] = [Self::Standard, Self::Research, Self::Papercuts];

    pub(super) fn of(doc: &Document) -> Self {
        match doc.field("kind") {
            Some("research") => Self::Research,
            Some("papercut") => Self::Papercuts,
            _ => Self::Standard,
        }
    }

    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Standard => "STANDARD",
            Self::Research => "RESEARCH",
            Self::Papercuts => "PAPERCUTS",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct BoardViewTab {
    pub(super) view: BoardView,
    /// Records matching the active Board filters.
    pub(super) count: usize,
    /// Records before Board filters; differs from `count` only while filtering.
    pub(super) total_count: usize,
}

pub(super) fn board_view_tabs(
    states: &[String],
    docs: &[Document],
    filters: &BoardFilters,
) -> Vec<BoardViewTab> {
    board_views(states)
        .into_iter()
        .map(|view| {
            let members = || {
                docs.iter()
                    .filter(|doc| is_board_visible_doc(doc) && view.includes(doc))
            };
            BoardViewTab {
                count: members()
                    .filter(|doc| board_filters_match(doc, filters))
                    .count(),
                total_count: members().count(),
                view: view.clone(),
            }
        })
        .collect()
}

/// Records in one section of a view, after Board filters. Counts every
/// matching record, including Subtasks nested in the STANDARD tree, so the
/// section counts add up to the tab count.
pub(super) fn board_section_count(
    docs: &[Document],
    view: &BoardView,
    filters: &BoardFilters,
    section: BoardSection,
) -> usize {
    docs.iter()
        .filter(|doc| is_board_visible_doc(doc) && view.includes(doc))
        .filter(|doc| BoardSection::of(doc) == section && board_filters_match(doc, filters))
        .count()
}

/// Static section header row: a label and a count. Not selectable.
pub(super) fn section_header_item(
    section: BoardSection,
    count: usize,
    theme: &TuiTheme,
) -> ListItem<'static> {
    ListItem::new(Line::from(vec![
        Span::styled(
            section.label(),
            theme.muted_style().add_modifier(Modifier::BOLD),
        ),
        Span::styled(format!(" {count}"), theme.muted_style()),
    ]))
}

/// Tab label for a Board view. When Board filters narrow a view, show the
/// filtered count against the unfiltered total so the two are distinguishable.
pub(super) fn board_view_title(tab: &BoardViewTab) -> String {
    if tab.count == tab.total_count {
        format!(" {} {} ", tab.view.label(), tab.count)
    } else {
        format!(" {} {}/{} ", tab.view.label(), tab.count, tab.total_count)
    }
}

pub(super) fn plural_suffix(count: usize) -> &'static str {
    if count == 1 {
        ""
    } else {
        "s"
    }
}

pub(super) fn display_state_label(state: &str) -> String {
    state.trim().replace(['-', '_'], " ").to_uppercase()
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct BoardRelationshipHints {
    pub(super) active_children: usize,
    pub(super) completed_children: usize,
}

impl BoardRelationshipHints {
    fn total_children(self) -> usize {
        self.active_children + self.completed_children
    }

    fn has_children(self) -> bool {
        self.total_children() > 0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct BoardRelatedChild {
    pub(super) id: String,
    pub(super) title: String,
    pub(super) state: String,
    pub(super) completed: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct BoardRelationshipContext {
    pub(super) task_role: Option<TaskRole>,
    pub(super) parent_relationship: Option<ParentRelationship>,
    pub(super) parent_id: Option<String>,
    pub(super) parent_title: Option<String>,
    pub(super) parent_missing: bool,
    pub(super) hierarchy_error: Option<String>,
    pub(super) active_children: Vec<BoardRelatedChild>,
    pub(super) completed_children: Vec<BoardRelatedChild>,
    pub(super) accord_counts: Option<crate::app::accord::AccordCounts>,
}

impl BoardRelationshipContext {
    pub(super) fn hints(&self) -> BoardRelationshipHints {
        BoardRelationshipHints {
            active_children: self.active_children.len(),
            completed_children: self.completed_children.len(),
        }
    }

    fn has_parent(&self) -> bool {
        self.parent_id.is_some()
    }

    fn has_children(&self) -> bool {
        self.hints().has_children()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum StateBoardEntryRole {
    Root,
    Child,
}

#[derive(Debug, Clone, Copy)]
pub(super) struct StateBoardEntry<'a> {
    pub(super) doc: &'a Document,
    pub(super) role: StateBoardEntryRole,
    pub(super) task_role: Option<TaskRole>,
    pub(super) depth: usize,
    pub(super) active_descendants: usize,
    pub(super) completed_descendants: usize,
    pub(super) hidden_matches: usize,
    pub(super) has_active_children: bool,
    pub(super) expanded: bool,
    pub(super) last_sibling: bool,
    /// Standard rows nest as a tree; research and papercut rows are flat and
    /// show `parentId` context instead.
    pub(super) section: BoardSection,
}

#[cfg(test)]
pub(super) fn state_board_entries<'a>(
    active_docs: &'a [Document],
    completed_logs: &[Document],
    state: &str,
    filters: &BoardFilters,
    expanded_ids: &BTreeSet<String>,
) -> Vec<StateBoardEntry<'a>> {
    let snapshot = TuiHierarchySnapshot::from_documents(active_docs, completed_logs);
    let Some(hierarchy) = snapshot.valid_index() else {
        return Vec::new();
    };
    state_board_entries_with_hierarchy(
        active_docs,
        completed_logs,
        &BoardView::State(state.to_string()),
        filters,
        expanded_ids,
        hierarchy,
    )
}

/// Flat research or papercut section: one row per active Board Task of that
/// kind in the view's state, in document order, with no ancestor-path
/// requirement. A row carries `parentId` context but never nests, and
/// references never contribute membership or hierarchy.
fn flat_section_entries<'a>(
    active_docs: &'a [Document],
    section: BoardSection,
    view: &BoardView,
    filters: &BoardFilters,
    hierarchy: &HierarchyIndex,
) -> Vec<StateBoardEntry<'a>> {
    active_docs
        .iter()
        .filter(|doc| is_board_visible_doc(doc) && is_task_doc(doc))
        .filter(|doc| BoardSection::of(doc) == section && view.includes(doc))
        .filter(|doc| board_filters_match(doc, filters))
        .map(|doc| StateBoardEntry {
            doc,
            role: StateBoardEntryRole::Root,
            task_role: hierarchy.task_role(doc).ok().flatten(),
            depth: 0,
            active_descendants: 0,
            completed_descendants: 0,
            hidden_matches: 0,
            has_active_children: false,
            expanded: false,
            last_sibling: false,
            section,
        })
        .collect()
}

/// All Board rows of a view in display order: the STANDARD tree, then the flat
/// RESEARCH and PAPERCUTS lists. Selection indexes this one sequence.
pub(super) fn state_board_entries_with_hierarchy<'a>(
    active_docs: &'a [Document],
    completed_logs: &[Document],
    view: &BoardView,
    filters: &BoardFilters,
    expanded_ids: &BTreeSet<String>,
    hierarchy: &HierarchyIndex,
) -> Vec<StateBoardEntry<'a>> {
    let mut entries = standard_board_entries(
        active_docs,
        completed_logs,
        view,
        filters,
        expanded_ids,
        hierarchy,
    );
    for section in [BoardSection::Research, BoardSection::Papercuts] {
        entries.extend(flat_section_entries(
            active_docs,
            section,
            view,
            filters,
            hierarchy,
        ));
    }
    entries
}

/// The STANDARD section tree. Research and papercut Tasks never render here;
/// they are transparent, so a standard descendant still nests under its
/// nearest standard ancestor.
fn standard_board_entries<'a>(
    active_docs: &'a [Document],
    completed_logs: &[Document],
    view: &BoardView,
    filters: &BoardFilters,
    expanded_ids: &BTreeSet<String>,
    hierarchy: &HierarchyIndex,
) -> Vec<StateBoardEntry<'a>> {
    let mut entries = Vec::new();
    for root in active_docs.iter().filter(|doc| {
        is_board_visible_doc(doc)
            && BoardSection::of(doc) == BoardSection::Standard
            && is_state_board_root(doc, active_docs, completed_logs)
    }) {
        let mut visited = BTreeSet::from([root.id().to_string()]);
        let root_matches_state = view.includes(root);
        let descendant_matches_state = is_task_doc(root)
            && task_subtree_matches_filters(
                root.id(),
                active_docs,
                completed_logs,
                view,
                filters,
                &mut visited,
            );
        // Cross-state ancestors remain as context, collapsed until explicitly opened.
        let subtree_matches =
            (root_matches_state && board_filters_match(root, filters)) || descendant_matches_state;
        if !subtree_matches {
            continue;
        }
        let (active_descendants, completed_descendants) = if is_task_doc(root) {
            count_task_descendants(
                root.id(),
                active_docs,
                completed_logs,
                &mut BTreeSet::from([root.id().to_string()]),
            )
        } else {
            (0, 0)
        };
        let has_active_children = active_descendants > 0;
        let expanded = expanded_ids.contains(root.id());
        let role = if normalized_parent_id(root).is_some_and(|parent_id| {
            completed_logs
                .iter()
                .any(|parent| parent.id() == parent_id && is_task_doc(parent))
        }) {
            StateBoardEntryRole::Child
        } else {
            StateBoardEntryRole::Root
        };
        entries.push(StateBoardEntry {
            doc: root,
            role,
            task_role: hierarchy.task_role(root).ok().flatten(),
            depth: 0,
            active_descendants,
            completed_descendants,
            hidden_matches: count_matching_descendants(
                root.id(),
                active_docs,
                completed_logs,
                view,
                filters,
            ),
            has_active_children,
            expanded,
            last_sibling: false,
            section: BoardSection::Standard,
        });
        if is_task_doc(root) {
            collect_visible_state_descendants(
                root.id(),
                1,
                (
                    active_docs,
                    completed_logs,
                    view,
                    filters,
                    expanded_ids,
                    expanded,
                    hierarchy,
                ),
                &mut BTreeSet::from([root.id().to_string()]),
                &mut entries,
            );
        }
    }
    mark_state_board_last_siblings(&mut entries);
    entries
}

pub(super) fn mark_state_board_last_siblings(entries: &mut [StateBoardEntry<'_>]) {
    for index in 0..entries.len() {
        let depth = entries[index].depth;
        if depth == 0 {
            continue;
        }
        entries[index].last_sibling = !entries[index + 1..]
            .iter()
            .take_while(|candidate| candidate.depth >= depth)
            .any(|candidate| candidate.depth == depth);
    }
}

pub(super) fn collect_visible_state_descendants<'a>(
    parent_id: &str,
    depth: usize,
    projection: (
        &'a [Document],
        &[Document],
        &BoardView,
        &BoardFilters,
        &BTreeSet<String>,
        bool,
        &HierarchyIndex,
    ),
    visited: &mut BTreeSet<String>,
    entries: &mut Vec<StateBoardEntry<'a>>,
) {
    let (active_docs, completed_logs, target_view, filters, expanded_ids, parent_open, hierarchy) =
        projection;
    for child in active_docs
        .iter()
        .filter(|doc| is_board_visible_doc(doc) && is_task_doc(doc))
        .filter(|doc| normalized_parent_id(doc).as_deref() == Some(parent_id))
    {
        if !visited.insert(child.id().to_string()) {
            continue;
        }
        if BoardSection::of(child) != BoardSection::Standard {
            collect_visible_state_descendants(
                child.id(),
                depth,
                (
                    active_docs,
                    completed_logs,
                    target_view,
                    filters,
                    expanded_ids,
                    parent_open,
                    hierarchy,
                ),
                visited,
                entries,
            );
            continue;
        }
        let mut match_visited = visited.clone();
        let subtree_matches = !filters.is_active()
            || (target_view.includes(child) && board_filters_match(child, filters))
            || task_subtree_matches_filters(
                child.id(),
                active_docs,
                completed_logs,
                target_view,
                filters,
                &mut match_visited,
            );
        if !parent_open || !subtree_matches {
            continue;
        }
        let (active_descendants, completed_descendants) = count_task_descendants(
            child.id(),
            active_docs,
            completed_logs,
            &mut BTreeSet::from([child.id().to_string()]),
        );
        let has_active_children = active_descendants > 0;
        let expanded = expanded_ids.contains(child.id());
        let task_role = hierarchy.task_role(child).ok().flatten();
        entries.push(StateBoardEntry {
            doc: child,
            role: StateBoardEntryRole::Child,
            task_role,
            depth,
            active_descendants,
            completed_descendants,
            hidden_matches: count_matching_descendants(
                child.id(),
                active_docs,
                completed_logs,
                target_view,
                filters,
            ),
            has_active_children,
            expanded,
            last_sibling: false,
            section: BoardSection::Standard,
        });
        collect_visible_state_descendants(
            child.id(),
            depth + 1,
            (
                active_docs,
                completed_logs,
                target_view,
                filters,
                expanded_ids,
                expanded,
                hierarchy,
            ),
            visited,
            entries,
        );
    }

    for completed in completed_logs
        .iter()
        .filter(|doc| is_task_doc(doc))
        .filter(|doc| normalized_parent_id(doc).as_deref() == Some(parent_id))
    {
        if visited.insert(completed.id().to_string()) && parent_open {
            collect_visible_state_descendants(
                completed.id(),
                depth + 1,
                (
                    active_docs,
                    completed_logs,
                    target_view,
                    filters,
                    expanded_ids,
                    true,
                    hierarchy,
                ),
                visited,
                entries,
            );
        }
    }
}

pub(super) fn is_state_board_root(
    doc: &Document,
    active_docs: &[Document],
    completed_logs: &[Document],
) -> bool {
    if !is_task_doc(doc) {
        return true;
    }
    let mut current = doc;
    let mut visited = vec![doc.id().to_string()];
    let mut saw_active_ancestor = false;
    loop {
        let Some(parent_id) = normalized_parent_id(current) else {
            return !saw_active_ancestor;
        };
        if let Some(cycle_start) = visited.iter().position(|id| id == &parent_id) {
            let cycle_root = visited[cycle_start..]
                .iter()
                .filter(|id| {
                    active_docs
                        .iter()
                        .any(|candidate| candidate.id() == id.as_str())
                })
                .min();
            return cycle_root.is_some_and(|id| id == doc.id());
        }
        visited.push(parent_id.clone());
        if let Some(parent) = active_docs
            .iter()
            .find(|candidate| candidate.id() == parent_id && is_task_doc(candidate))
        {
            // Research and papercut ancestors are not in the tree, so they
            // never make a standard Task a child.
            saw_active_ancestor |= BoardSection::of(parent) == BoardSection::Standard;
            current = parent;
            continue;
        }
        if let Some(parent) = completed_logs
            .iter()
            .find(|candidate| candidate.id() == parent_id && is_task_doc(candidate))
        {
            current = parent;
            continue;
        }
        return !saw_active_ancestor;
    }
}

fn count_matching_descendants(
    parent_id: &str,
    active_docs: &[Document],
    completed_logs: &[Document],
    target_view: &BoardView,
    filters: &BoardFilters,
) -> usize {
    fn walk(
        parent_id: &str,
        active: &[Document],
        logs: &[Document],
        view: &BoardView,
        filters: &BoardFilters,
        visited: &mut BTreeSet<String>,
    ) -> usize {
        let mut count = 0;
        for child in active.iter().chain(logs).filter(|doc| {
            is_task_doc(doc) && normalized_parent_id(doc).as_deref() == Some(parent_id)
        }) {
            if !visited.insert(child.id().to_string()) {
                continue;
            }
            if child.location == DocumentLocation::Board
                && is_board_visible_doc(child)
                && view.includes(child)
                && board_filters_match(child, filters)
            {
                count += 1;
            }
            count += walk(child.id(), active, logs, view, filters, visited);
        }
        count
    }
    walk(
        parent_id,
        active_docs,
        completed_logs,
        target_view,
        filters,
        &mut BTreeSet::from([parent_id.to_string()]),
    )
}

pub(super) fn task_subtree_matches_filters(
    parent_id: &str,
    active_docs: &[Document],
    completed_logs: &[Document],
    target_view: &BoardView,
    filters: &BoardFilters,
    visited: &mut BTreeSet<String>,
) -> bool {
    let active_match = active_docs
        .iter()
        .filter(|doc| is_board_visible_doc(doc) && is_task_doc(doc))
        .filter(|doc| normalized_parent_id(doc).as_deref() == Some(parent_id))
        .any(|child| {
            visited.insert(child.id().to_string())
                && ((BoardSection::of(child) == BoardSection::Standard
                    && target_view.includes(child)
                    && board_filters_match(child, filters))
                    || task_subtree_matches_filters(
                        child.id(),
                        active_docs,
                        completed_logs,
                        target_view,
                        filters,
                        visited,
                    ))
        });
    active_match
        || completed_logs
            .iter()
            .filter(|doc| is_task_doc(doc))
            .filter(|doc| normalized_parent_id(doc).as_deref() == Some(parent_id))
            .any(|completed| {
                visited.insert(completed.id().to_string())
                    && task_subtree_matches_filters(
                        completed.id(),
                        active_docs,
                        completed_logs,
                        target_view,
                        filters,
                        visited,
                    )
            })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum EpicBoardEntryRole {
    Epic,
    Task,
    Subtask,
}

#[derive(Debug, Clone, Copy)]
pub(super) struct EpicBoardEntry<'a> {
    pub(super) doc: &'a Document,
    pub(super) role: EpicBoardEntryRole,
    pub(super) depth: usize,
    pub(super) active_descendants: usize,
    pub(super) completed_descendants: usize,
}

#[cfg(test)]
pub(super) fn epic_board_entries<'a>(
    active_docs: &'a [Document],
    completed_logs: &[Document],
    filters: &BoardFilters,
) -> Vec<EpicBoardEntry<'a>> {
    let snapshot = TuiHierarchySnapshot::from_documents(active_docs, completed_logs);
    let Some(hierarchy) = snapshot.valid_index() else {
        return Vec::new();
    };
    epic_board_entries_with_hierarchy(active_docs, completed_logs, filters, hierarchy)
}

pub(super) fn epic_board_entries_with_hierarchy<'a>(
    active_docs: &'a [Document],
    completed_logs: &[Document],
    filters: &BoardFilters,
    hierarchy: &HierarchyIndex,
) -> Vec<EpicBoardEntry<'a>> {
    let mut entries = Vec::new();

    for epic in active_docs.iter().filter(|doc| {
        is_board_visible_doc(doc) && matches!(hierarchy.task_role(doc), Ok(Some(TaskRole::Epic)))
    }) {
        let mut visited = BTreeSet::from([epic.id().to_string()]);
        let mut descendants = Vec::new();
        collect_visible_epic_descendants(
            epic.id(),
            1,
            (active_docs, completed_logs, filters, hierarchy),
            &mut visited,
            &mut descendants,
        );
        if !board_filters_match(epic, filters) && descendants.is_empty() {
            continue;
        }
        let (active_descendants, completed_descendants) = count_task_descendants(
            epic.id(),
            active_docs,
            completed_logs,
            &mut BTreeSet::from([epic.id().to_string()]),
        );
        entries.push(EpicBoardEntry {
            doc: epic,
            role: EpicBoardEntryRole::Epic,
            depth: 0,
            active_descendants,
            completed_descendants,
        });
        entries.extend(
            descendants
                .into_iter()
                .map(|(doc, depth, role)| EpicBoardEntry {
                    doc,
                    role: match role {
                        TaskRole::Task => EpicBoardEntryRole::Task,
                        TaskRole::Subtask => EpicBoardEntryRole::Subtask,
                        TaskRole::Epic => EpicBoardEntryRole::Epic,
                    },
                    depth,
                    active_descendants: 0,
                    completed_descendants: 0,
                }),
        );
    }
    entries
}

pub(super) fn collect_visible_epic_descendants<'a>(
    parent_id: &str,
    depth: usize,
    projection: (&'a [Document], &[Document], &BoardFilters, &HierarchyIndex),
    visited: &mut BTreeSet<String>,
    entries: &mut Vec<(&'a Document, usize, TaskRole)>,
) -> bool {
    let (active_docs, completed_logs, filters, hierarchy) = projection;
    let mut any_visible = false;

    for child in active_docs
        .iter()
        .filter(|doc| is_board_visible_doc(doc) && is_task_doc(doc))
        .filter(|doc| normalized_parent_id(doc).as_deref() == Some(parent_id))
    {
        if !visited.insert(child.id().to_string()) {
            continue;
        }
        let Ok(Some(role @ (TaskRole::Task | TaskRole::Subtask))) = hierarchy.task_role(child)
        else {
            continue;
        };
        let insert_at = entries.len();
        entries.push((child, depth, role));
        let descendant_visible = collect_visible_epic_descendants(
            child.id(),
            depth + 1,
            (active_docs, completed_logs, filters, hierarchy),
            visited,
            entries,
        );
        if board_filters_match(child, filters) || descendant_visible {
            any_visible = true;
        } else {
            entries.remove(insert_at);
        }
    }

    for completed in completed_logs
        .iter()
        .filter(|doc| is_task_doc(doc))
        .filter(|doc| normalized_parent_id(doc).as_deref() == Some(parent_id))
    {
        if !visited.insert(completed.id().to_string()) {
            continue;
        }
        if collect_visible_epic_descendants(
            completed.id(),
            depth + 1,
            (active_docs, completed_logs, filters, hierarchy),
            visited,
            entries,
        ) {
            any_visible = true;
        }
    }

    any_visible
}

pub(super) fn count_task_descendants(
    parent_id: &str,
    active_docs: &[Document],
    completed_logs: &[Document],
    visited: &mut BTreeSet<String>,
) -> (usize, usize) {
    let mut active = 0;
    let mut completed = 0;

    for doc in active_docs
        .iter()
        .filter(|doc| is_board_visible_doc(doc) && is_task_doc(doc))
        .filter(|doc| normalized_parent_id(doc).as_deref() == Some(parent_id))
    {
        if visited.insert(doc.id().to_string()) {
            active += 1;
            let nested = count_task_descendants(doc.id(), active_docs, completed_logs, visited);
            active += nested.0;
            completed += nested.1;
        }
    }

    for doc in completed_logs
        .iter()
        .filter(|doc| is_task_doc(doc))
        .filter(|doc| normalized_parent_id(doc).as_deref() == Some(parent_id))
    {
        if visited.insert(doc.id().to_string()) {
            if resolution_outcome(doc) == RESOLUTION_OUTCOME_COMPLETED {
                completed += 1;
            }
            let nested = count_task_descendants(doc.id(), active_docs, completed_logs, visited);
            active += nested.0;
            completed += nested.1;
        }
    }

    (active, completed)
}

pub(super) fn hierarchy_index_for(
    active_docs: &[Document],
    completed_logs: &[Document],
) -> Result<HierarchyIndex, CliError> {
    Ok(HierarchyIndex::from_documents(
        active_docs
            .iter()
            .chain(completed_logs.iter())
            .cloned()
            .collect(),
    )?)
}

#[cfg(test)]
pub(super) fn relationship_context_for_doc(
    doc: &Document,
    active_docs: &[Document],
    completed_logs: &[Document],
) -> BoardRelationshipContext {
    let snapshot = TuiHierarchySnapshot::from_documents(active_docs, completed_logs);
    relationship_context_for_doc_with_hierarchy(
        doc,
        active_docs,
        completed_logs,
        snapshot.index.as_ref(),
    )
}

pub(super) fn relationship_context_for_doc_with_hierarchy(
    doc: &Document,
    active_docs: &[Document],
    completed_logs: &[Document],
    hierarchy: Option<&HierarchyIndex>,
) -> BoardRelationshipContext {
    let (task_role, parent_relationship, hierarchy_error) = match hierarchy {
        Some(hierarchy) => {
            let task_role = hierarchy.task_role(doc);
            let relationship = hierarchy.relationship(doc);
            let validation = if doc.doc_type() == "task" {
                hierarchy.validate_task_hierarchy(doc).map(|_| ())
            } else {
                Ok(())
            };
            match (task_role, relationship, validation) {
                (Ok(role), Ok(relationship), Ok(())) => (role, relationship, None),
                (role, relationship, Err(error)) => (
                    role.ok().flatten(),
                    relationship.ok().flatten(),
                    Some(error.message.clone()),
                ),
                (Err(error), _, _) | (_, Err(error), _) => {
                    (None, None, Some(error.message.clone()))
                }
            }
        }
        None => (
            None,
            None,
            Some("Validation failed: hierarchy snapshot is unavailable".to_string()),
        ),
    };
    let parent_id = normalized_parent_id(doc).filter(|parent_id| parent_id.as_str() != doc.id());
    let parent_doc = parent_id.as_deref().and_then(|parent_id| {
        active_docs
            .iter()
            .chain(completed_logs.iter())
            .find(|candidate| candidate.id() == parent_id)
    });
    let parent_title = parent_doc.map(|parent| parent.title().to_string());
    let parent_missing = parent_id.is_some() && parent_doc.is_none();
    let active_children = if is_task_doc(doc) {
        active_docs
            .iter()
            .filter(|child| is_task_doc(child))
            .filter(|child| normalized_parent_id(child).as_deref() == Some(doc.id()))
            .filter(|child| child.id() != doc.id())
            .map(|child| related_child_summary(child, false))
            .collect::<Vec<_>>()
    } else {
        Vec::new()
    };
    let completed_children = if is_task_doc(doc) {
        completed_logs
            .iter()
            .filter(|child| is_task_doc(child))
            .filter(|child| normalized_parent_id(child).as_deref() == Some(doc.id()))
            .filter(|child| child.id() != doc.id())
            .map(|child| related_child_summary(child, true))
            .collect::<Vec<_>>()
    } else {
        Vec::new()
    };
    BoardRelationshipContext {
        task_role,
        parent_relationship,
        parent_id,
        parent_title,
        parent_missing,
        hierarchy_error,
        active_children,
        completed_children,
        accord_counts: None,
    }
}

pub(super) fn related_child_summary(doc: &Document, completed: bool) -> BoardRelatedChild {
    BoardRelatedChild {
        id: doc.id().to_string(),
        title: doc.title().to_string(),
        state: if completed {
            resolution_outcome(doc).to_string()
        } else {
            document_state_label(doc)
        },
        completed,
    }
}

pub(super) fn normalized_parent_id(doc: &Document) -> Option<String> {
    doc.field("parentId")
        .map(str::trim)
        .filter(|parent_id| !parent_id.is_empty())
        .map(ToOwned::to_owned)
}

#[cfg(test)]
pub(super) fn board_item_lines_for_doc(
    doc: &Document,
    theme: &TuiTheme,
    content_width: usize,
    show_doc_type: bool,
    expanded: bool,
    selected: bool,
) -> Vec<Line<'static>> {
    board_item_lines_for_doc_with_context(
        doc,
        theme,
        content_width,
        show_doc_type,
        &BoardRelationshipContext::default(),
        expanded,
        selected,
    )
}

#[cfg(test)]
pub(super) fn board_item_lines_for_doc_with_context(
    doc: &Document,
    theme: &TuiTheme,
    content_width: usize,
    show_doc_type: bool,
    relationship_context: &BoardRelationshipContext,
    expanded: bool,
    selected: bool,
) -> Vec<Line<'static>> {
    board_item_lines_for_doc_with_context_and_limit(
        doc,
        theme,
        relationship_context,
        (
            content_width,
            show_doc_type,
            INLINE_PREVIEW_MAX_LINES,
            expanded,
            selected,
        ),
    )
}

#[cfg(test)]
pub(super) fn board_item_lines_for_doc_with_context_and_limit(
    doc: &Document,
    theme: &TuiTheme,
    relationship_context: &BoardRelationshipContext,
    layout: (usize, bool, usize, bool, bool),
) -> Vec<Line<'static>> {
    let (content_width, show_doc_type, preview_line_limit, expanded, selected) = layout;
    // Board rows are intentionally sparse. The Board is for scanning and choosing work;
    // details belong in expanded rows and the detail pane. Relationship context is shown
    // as nesting/expanded-row content, not noisy parent-id chips.
    let chips = board_scan_chips(
        doc,
        relationship_context.task_role,
        BoardSection::Standard,
        theme,
    );

    let mut lines = vec![board_row_line(
        doc,
        theme,
        chips,
        (
            content_width,
            show_doc_type,
            doc.id().to_string(),
            0,
            selected,
        ),
    )];
    if expanded {
        lines.extend(inline_preview_lines_for_doc_with_context(
            doc,
            theme,
            relationship_context,
            content_width,
            preview_line_limit,
        ));
    }
    lines
}

pub(super) fn board_scan_chips(
    doc: &Document,
    task_role: Option<TaskRole>,
    section: BoardSection,
    theme: &TuiTheme,
) -> Vec<(String, Style)> {
    let priority = doc.field("priority").unwrap_or("-");
    let mut chips = Vec::new();
    if let Some(priority_chip) = priority_chip(priority, theme) {
        chips.push((priority_chip, theme.priority_chip_style(priority)));
    }
    if task_role == Some(TaskRole::Epic) {
        chips.push((
            chip_text("EPIC", theme),
            theme.progress_chip_style(StatusTone::Accent),
        ));
    }
    // A research or papercut row sits under its own section header, which
    // already names the kind.
    if let Some((kind_chip, tone)) =
        kind_chip(doc, theme).filter(|_| section == BoardSection::Standard)
    {
        chips.push((kind_chip, theme.progress_chip_style(tone)));
    }
    for (tag_chip, tone) in work_type_tag_chips(doc, theme) {
        chips.push((tag_chip, theme.progress_chip_style(tone)));
    }
    if let Some((visual_chip, tone)) = validation_visual_chip(doc, theme) {
        chips.push((visual_chip, theme.progress_chip_style(tone)));
    }
    for (tag_chip, tone) in configured_tag_chips(doc, theme) {
        chips.push((tag_chip, theme.progress_chip_style(tone)));
    }
    if let Some(accord) = accord_status(doc).filter(|status| {
        board_should_surface_accord_status(status, theme)
            // In validation the Task awaits explicit human judgment; the
            // delivered accord is intentionally omitted so the row has one
            // unambiguous chip.
            && !(document_state_label(doc) == "validation"
                && normalized_accord_status(status) == "delivered")
    }) {
        chips.push((status_chip(accord, theme), theme.accord_chip_style(accord)));
    }
    if let Some((completed, total)) = subtask_progress(doc).filter(|(completed, total)| {
        !theme.badge_disabled("subtasks")
            && !theme.badge_disabled("subtask-progress")
            && (*completed > 0 || completed == total)
    }) {
        let tone = if completed == total {
            StatusTone::Success
        } else {
            StatusTone::Warning
        };
        chips.push((
            chip_text(&format!("{completed}/{total}"), theme),
            theme.progress_chip_style(tone),
        ));
    }
    chips
}

pub(super) fn state_list_item_for_entry(
    entry: &StateBoardEntry<'_>,
    relationship_context: &BoardRelationshipContext,
    theme: &TuiTheme,
    layout: (usize, bool, usize, bool, bool),
) -> ListItem<'static> {
    let (content_width, show_doc_type, preview_line_limit, preview_expanded, selected) = layout;
    ListItem::new(state_lines_for_entry(
        entry,
        relationship_context,
        theme,
        (
            content_width,
            show_doc_type,
            preview_line_limit,
            preview_expanded,
            selected,
        ),
    ))
}

pub(super) fn state_lines_for_entry(
    entry: &StateBoardEntry<'_>,
    relationship_context: &BoardRelationshipContext,
    theme: &TuiTheme,
    layout: (usize, bool, usize, bool, bool),
) -> Vec<Line<'static>> {
    let (content_width, show_doc_type, preview_line_limit, preview_expanded, selected) = layout;
    let doc = entry.doc;
    debug_assert!(entry.task_role.is_none() || is_task_doc(doc));
    let meta_width = content_width.saturating_div(2).min(32);
    let right_meta = if !entry.expanded && entry.hidden_matches > 0 {
        format!(
            "{} {} hidden",
            entry.hidden_matches,
            if entry.hidden_matches == 1 {
                "match"
            } else {
                "matches"
            }
        )
    } else if entry.active_descendants + entry.completed_descendants > 0 {
        truncate(
            &descendant_rollup(entry.active_descendants, entry.completed_descendants),
            meta_width,
        )
    } else {
        String::new()
    };
    let mut chips = vec![(state_hierarchy_prefix(entry), theme.muted_style())];
    chips.push(board_id_chip(doc, theme));
    let state = compact_epic_state(&document_state_label(doc));
    chips.push((
        chip_text(&format!("{state:<4}"), theme),
        theme.state_chip_style(&document_state_label(doc)),
    ));
    if entry.section != BoardSection::Standard {
        if let Some(parent_context) = parent_context_chip(relationship_context) {
            chips.push((truncate(&parent_context, meta_width), theme.muted_style()));
        }
    }
    match entry.role {
        StateBoardEntryRole::Root => {
            chips.extend(board_scan_chips(doc, entry.task_role, entry.section, theme));
        }
        StateBoardEntryRole::Child if entry.depth == 0 => {
            chips.extend(board_scan_chips(doc, entry.task_role, entry.section, theme));
        }
        StateBoardEntryRole::Child => {}
    }
    let mut lines = vec![board_row_line(
        doc,
        theme,
        chips,
        (
            content_width,
            show_doc_type && entry.depth == 0,
            right_meta,
            0,
            selected,
        ),
    )];
    if preview_expanded {
        lines.extend(inline_preview_lines_for_doc_with_context(
            doc,
            theme,
            relationship_context,
            content_width,
            preview_line_limit,
        ));
    }
    lines
}

/// Human-readable `parentId` context for a flat research or papercut row.
/// References are loose links and never appear here.
pub(super) fn parent_context_chip(
    relationship_context: &BoardRelationshipContext,
) -> Option<String> {
    let parent_id = relationship_context.parent_id.as_deref()?;
    if relationship_context.parent_missing {
        return Some(format!("↳ missing parent {parent_id}"));
    }
    let role = relationship_context
        .parent_relationship
        .map(ParentRelationship::human_label)
        .unwrap_or("Parent");
    Some(match relationship_context.parent_title.as_deref() {
        Some(title) => format!("↳ {role}: {title} ({parent_id})"),
        None => format!("↳ {role}: {parent_id}"),
    })
}

pub(super) fn state_hierarchy_prefix(entry: &StateBoardEntry<'_>) -> String {
    if entry.depth == 0 {
        return if entry.has_active_children {
            if entry.expanded {
                "▾"
            } else {
                "▸"
            }
        } else {
            " "
        }
        .to_string();
    }
    let branch = if entry.last_sibling { "└" } else { "├" };
    let disclosure = if entry.has_active_children {
        if entry.expanded {
            "▾"
        } else {
            "▸"
        }
    } else {
        "─"
    };
    format!(
        "{}{}{}",
        "│  ".repeat(entry.depth.saturating_sub(1)),
        branch,
        disclosure
    )
}

pub(super) fn epic_list_item_for_entry(
    entry: &EpicBoardEntry<'_>,
    relationship_context: &BoardRelationshipContext,
    theme: &TuiTheme,
    content_width: usize,
    preview_line_limit: usize,
    expanded: bool,
    selected: bool,
) -> ListItem<'static> {
    ListItem::new(epic_lines_for_entry(
        entry,
        relationship_context,
        theme,
        content_width,
        preview_line_limit,
        expanded,
        selected,
    ))
}

pub(super) fn epic_lines_for_entry(
    entry: &EpicBoardEntry<'_>,
    relationship_context: &BoardRelationshipContext,
    theme: &TuiTheme,
    content_width: usize,
    preview_line_limit: usize,
    expanded: bool,
    selected: bool,
) -> Vec<Line<'static>> {
    let doc = entry.doc;
    let mut lines = vec![epic_row_line(
        entry,
        relationship_context,
        theme,
        content_width,
        selected,
    )];
    if expanded {
        lines.extend(inline_preview_lines_for_doc_with_context(
            doc,
            theme,
            relationship_context,
            content_width,
            preview_line_limit,
        ));
    }
    lines
}

pub(super) const EPIC_META_COLUMN_WIDTH: usize = 32;
pub(super) const EPIC_MIN_TITLE_WIDTH: usize = 8;

pub(super) fn epic_row_line(
    entry: &EpicBoardEntry<'_>,
    relationship_context: &BoardRelationshipContext,
    theme: &TuiTheme,
    content_width: usize,
    selected: bool,
) -> Line<'static> {
    let doc = entry.doc;
    let indent = "  ".repeat(entry.depth);
    let title_style = if selected {
        theme.board_selected_title_style()
    } else {
        theme.text_style().add_modifier(Modifier::BOLD)
    };
    let mut prefix = vec![Span::styled(indent.clone(), theme.muted_style())];
    let mut prefix_width = match entry.role {
        EpicBoardEntryRole::Epic => {
            prefix.push(Span::styled(
                chip_text("EPIC", theme),
                theme.progress_chip_style(StatusTone::Accent),
            ));
            prefix.push(Span::raw(" "));
            text_width(&indent) + text_width(&chip_text("EPIC", theme)) + 1
        }
        EpicBoardEntryRole::Task => {
            let state = compact_epic_state(&document_state_label(doc));
            prefix.push(Span::styled(
                chip_text(&format!("{state:<4}"), theme),
                theme.state_chip_style(&document_state_label(doc)),
            ));
            prefix.push(Span::raw(" "));
            text_width(&indent) + text_width(&chip_text(&format!("{state:<4}"), theme)) + 1
        }
        EpicBoardEntryRole::Subtask => {
            let state = compact_epic_state(&document_state_label(doc));
            prefix.push(Span::styled(
                chip_text("SUB", theme),
                theme.progress_chip_style(StatusTone::Accent),
            ));
            prefix.push(Span::raw(" "));
            prefix.push(Span::styled(
                chip_text(&format!("{state:<4}"), theme),
                theme.state_chip_style(&document_state_label(doc)),
            ));
            prefix.push(Span::raw(" "));
            text_width(&indent)
                + text_width(&chip_text("SUB", theme))
                + text_width(&chip_text(&format!("{state:<4}"), theme))
                + 2
        }
    };
    let (id_chip, id_style) = board_id_chip(doc, theme);
    prefix_width += text_width(&id_chip) + 1;
    prefix.push(Span::styled(id_chip, id_style));
    prefix.push(Span::raw(" "));

    let meta_column_width = EPIC_META_COLUMN_WIDTH
        .min(content_width.saturating_sub(prefix_width + EPIC_MIN_TITLE_WIDTH + 1));
    let show_meta = meta_column_width >= 7;
    let meta_column_width = if show_meta { meta_column_width } else { 0 };
    let raw_meta = match entry.role {
        EpicBoardEntryRole::Epic => {
            descendant_rollup(entry.active_descendants, entry.completed_descendants)
        }
        EpicBoardEntryRole::Task | EpicBoardEntryRole::Subtask => compact_relationship_meta(
            relationship_context.parent_id.as_deref().unwrap_or("?"),
            doc.id(),
            meta_column_width,
        ),
    };
    let meta = if show_meta {
        truncate(&raw_meta, meta_column_width)
    } else {
        String::new()
    };
    let title_width =
        content_width.saturating_sub(prefix_width + meta_column_width + usize::from(show_meta));
    let title = truncate(doc.title(), title_width);
    let spacer_width = content_width
        .saturating_sub(prefix_width + text_width(&title) + meta_column_width)
        .max(usize::from(show_meta));

    prefix.push(Span::styled(title, title_style));
    prefix.push(Span::raw(" ".repeat(spacer_width)));
    if show_meta {
        prefix.push(Span::styled(
            format!("{meta:<meta_column_width$}"),
            theme.muted_style(),
        ));
    }
    Line::from(prefix)
}

pub(super) fn board_id_chip(doc: &Document, theme: &TuiTheme) -> (String, Style) {
    let id = doc
        .id()
        .strip_prefix("task-")
        .map(|suffix| format!("#{suffix}"))
        .unwrap_or_else(|| doc.id().to_string());
    (chip_text(&id, theme), theme.muted_style())
}

pub(super) fn compact_epic_state(state: &str) -> String {
    match normalize_filter_value(state).as_str() {
        "todo" => "TODO".to_string(),
        "in-progress" | "inprogress" | "doing" => "WIP".to_string(),
        "validation" | "review" => "VAL".to_string(),
        "blocked" => "BLK".to_string(),
        "ready" => "RDY".to_string(),
        "backlog" => "BACK".to_string(),
        "unfiled" => "UNFD".to_string(),
        "" => "UNFD".to_string(),
        other => truncate(&other.to_ascii_uppercase().replace('_', "-"), 4),
    }
}

pub(super) fn compact_relationship_meta(parent_id: &str, child_id: &str, width: usize) -> String {
    let full = format!("{parent_id} → {child_id}");
    if text_width(&full) <= width {
        return full;
    }
    if width < 7 {
        return String::new();
    }
    let id_width = width.saturating_sub(3);
    let parent_width = id_width / 2;
    let child_width = id_width.saturating_sub(parent_width);
    format!(
        "{} → {}",
        truncate(parent_id, parent_width),
        truncate(child_id, child_width)
    )
}

pub(super) fn board_row_line(
    doc: &Document,
    theme: &TuiTheme,
    chips: Vec<(String, Style)>,
    layout: (usize, bool, String, usize, bool),
) -> Line<'static> {
    let (content_width, show_doc_type, right_meta, depth, selected) = layout;
    let doc_type = doc_type_badge(doc, show_doc_type);
    let indent_width = depth.saturating_mul(3);
    let chip_width = chips
        .iter()
        .map(|(chip, _)| text_width(chip))
        .sum::<usize>()
        + chips.len();
    let doc_type_width = doc_type
        .as_ref()
        .map(|badge| text_width(badge) + 1)
        .unwrap_or(0);
    let title_separator_width = if chip_width > 0 || doc_type_width > 0 || indent_width > 0 {
        1
    } else {
        0
    };
    let base_width = indent_width + doc_type_width + chip_width + title_separator_width;
    let max_meta_width = content_width.saturating_sub(base_width).saturating_sub(1);
    let right_meta = truncate(&right_meta, max_meta_width);
    let meta_width = text_width(&right_meta);
    let spacer_min_width = if right_meta.is_empty() { 0 } else { 1 };
    let fixed_width = base_width + spacer_min_width + meta_width;
    let title_width = content_width.saturating_sub(fixed_width);
    let title = truncate(doc.title(), title_width);
    let used_before_meta =
        indent_width + doc_type_width + chip_width + title_separator_width + text_width(&title);
    let spacer_width = content_width
        .saturating_sub(used_before_meta + meta_width)
        .max(spacer_min_width);

    let mut spans = Vec::new();
    if indent_width > 0 {
        spans.push(Span::styled("  └".to_string(), theme.muted_style()));
        if indent_width > 3 {
            spans.push(Span::raw(" ".repeat(indent_width - 3)));
        }
    }
    if let Some(doc_type) = doc_type {
        spans.push(Span::styled(doc_type, theme.board_doc_type_style()));
        spans.push(Span::raw(" "));
    }
    for (index, (chip, style)) in chips.into_iter().enumerate() {
        if index > 0 || doc_type_width > 0 || indent_width > 0 {
            spans.push(Span::raw(" "));
        }
        spans.push(Span::styled(chip, style));
    }
    if chip_width > 0 || doc_type_width > 0 || indent_width > 0 {
        spans.push(Span::raw(" "));
    }
    let title_style = if selected {
        theme.board_selected_title_style()
    } else {
        theme.text_style().add_modifier(Modifier::BOLD)
    };
    spans.push(Span::styled(title, title_style));
    spans.push(Span::raw(" ".repeat(spacer_width)));
    spans.push(Span::styled(right_meta, theme.muted_style()));
    Line::from(spans)
}

pub(super) fn descendant_rollup(active: usize, completed: usize) -> String {
    match (active, completed) {
        (0, 0) => "no descendants".to_string(),
        (active, 0) => format!("{active} active"),
        (0, completed) => format!("{completed} logged"),
        (active, completed) => format!("{active} active · {completed} logged"),
    }
}

pub(super) fn relationship_detail_summary(context: &BoardRelationshipContext) -> String {
    let hints = context.hints();
    let mut parts = Vec::new();
    if hints.active_children > 0 {
        parts.push(format!(
            "{} active {}",
            hints.active_children,
            if hints.active_children == 1 {
                "child"
            } else {
                "children"
            }
        ));
    }
    if hints.completed_children > 0 {
        parts.push(format!(
            "{} archived {} in Logs",
            hints.completed_children,
            if hints.completed_children == 1 {
                "child"
            } else {
                "children"
            }
        ));
    }
    if parts.len() > 1 {
        format!("{} ({} total)", parts.join(", "), hints.total_children())
    } else if parts.is_empty() {
        "no linked children".to_string()
    } else {
        parts.join(", ")
    }
}

pub(super) fn doc_type_badge(doc: &Document, show_doc_type: bool) -> Option<String> {
    let doc_type = doc.doc_type().trim();
    if doc_type.is_empty() || (!show_doc_type && doc_type == "task") {
        None
    } else {
        Some(doc_type.to_string())
    }
}

pub(super) fn is_task_doc(doc: &Document) -> bool {
    doc.doc_type() == "task"
}

pub(super) fn priority_chip(priority: &str, theme: &TuiTheme) -> Option<String> {
    let normalized = priority.trim().to_ascii_lowercase();
    let (label, badge_id) = match normalized.as_str() {
        "critical" | "urgent" => ("CRIT".to_string(), "priority:critical"),
        "high" => ("HIGH".to_string(), "priority:high"),
        "medium" | "med" => ("MED".to_string(), "priority:medium"),
        "low" => ("LOW".to_string(), "priority:low"),
        "" | "-" | "none" => return None,
        other => (
            other.chars().take(4).collect::<String>().to_uppercase(),
            "priority:other",
        ),
    };
    if theme.badge_disabled("priority") || theme.badge_disabled(badge_id) {
        return None;
    }
    Some(chip_text(&label, theme))
}

/// Badge for a research or papercut Task, read from `kind` only. The Epic
/// badge comes from the derived hierarchy role. Opt out with the `research` or
/// `papercut` badge id.
pub(super) fn kind_chip(doc: &Document, theme: &TuiTheme) -> Option<(String, StatusTone)> {
    let (kind, label, tone) = match doc.field("kind")? {
        "research" => ("research", "RESEARCH", StatusTone::Accent),
        "papercut" => ("papercut", "PAPERCUT", StatusTone::Sand),
        _ => return None,
    };
    (!theme.badge_disabled(kind)).then(|| (chip_text(label, theme), tone))
}

pub(super) fn work_type_tag_chips(doc: &Document, theme: &TuiTheme) -> Vec<(String, StatusTone)> {
    let tags = document_tags(doc);
    let mut chips = Vec::new();
    for (tag, default_label) in [
        ("spike", "SPIKE"),
        ("deliverable", "DELIVERABLE"),
        ("bug", "BUG"),
        ("feat", "FEAT"),
        ("chore", "CHORE"),
    ] {
        if tags.iter().any(|candidate| tag_matches(candidate, tag))
            && !theme.badge_disabled(tag)
            && !theme.badge_disabled(&format!("tag:{tag}"))
        {
            chips.push(configured_or_default_tag_chip(
                tag,
                default_label,
                default_tag_tone(tag),
                theme,
            ));
        }
    }
    chips
}

pub(super) fn configured_tag_chips(doc: &Document, theme: &TuiTheme) -> Vec<(String, StatusTone)> {
    document_tags(doc)
        .into_iter()
        .filter(|tag| !is_builtin_board_tag(tag))
        .filter_map(|tag| {
            theme
                .tag_badge(&tag)
                .map(|config| (chip_text(&config.label_for(&tag), theme), config.tone()))
        })
        .collect()
}

pub(super) fn configured_or_default_tag_chip(
    tag: &str,
    default_label: &str,
    default_tone: StatusTone,
    theme: &TuiTheme,
) -> (String, StatusTone) {
    if let Some(config) = theme.tag_badge(tag) {
        (chip_text(&config.label_for(tag), theme), config.tone())
    } else {
        (chip_text(default_label, theme), default_tone)
    }
}

pub(super) fn is_builtin_board_tag(tag: &str) -> bool {
    ["spike", "deliverable", "bug", "feat", "chore"]
        .iter()
        .any(|candidate| tag_matches(tag, candidate))
}

pub(super) fn tag_matches(candidate: &str, expected: &str) -> bool {
    candidate.trim().eq_ignore_ascii_case(expected)
}

pub(super) fn board_filter_bar_line(filters: &BoardFilters, theme: &TuiTheme) -> Line<'static> {
    let mut spans = vec![
        Span::styled(
            " FILTERS ",
            theme
                .status_style(StatusTone::Warning)
                .add_modifier(Modifier::BOLD),
        ),
        Span::raw(" "),
    ];

    if let Some(kind) = filters.kind.as_deref() {
        spans.push(Span::styled(" kind ", theme.muted_style()));
        spans.push(Span::styled(
            chip_text(&kind.to_uppercase(), theme),
            theme.progress_chip_style(StatusTone::Accent),
        ));
        spans.push(Span::raw(" "));
    }
    if let Some(tag) = filters.tag.as_deref() {
        spans.push(Span::styled(
            chip_text(&format!("#{}", tag), theme),
            theme.progress_chip_style(StatusTone::Accent),
        ));
        spans.push(Span::raw(" "));
    }
    if let Some(priority) = filters.priority.as_deref() {
        spans.push(Span::styled(" priority ", theme.muted_style()));
        spans.push(Span::styled(
            chip_text(priority, theme),
            theme.priority_chip_style(priority),
        ));
        spans.push(Span::raw(" "));
    }
    if filters.delivered_untriaged {
        spans.push(Span::styled(
            chip_text("DELIVERED · UNTRIAGED", theme),
            theme.accord_chip_style("delivered"),
        ));
        spans.push(Span::raw(" "));
    }
    if !filters.hidden_tags.is_empty() {
        spans.push(Span::styled(
            chip_text(&filters.hidden_tags_label(), theme),
            theme.progress_chip_style(StatusTone::Muted),
        ));
        spans.push(Span::raw(" "));
    }
    spans.push(Span::styled(" f change or clear ", theme.muted_style()));
    Line::from(spans)
}

pub(super) fn board_filters_match(doc: &Document, filters: &BoardFilters) -> bool {
    if !filters.hidden_tags.is_empty()
        && document_tags(doc).iter().any(|candidate| {
            filters
                .hidden_tags
                .iter()
                .any(|hidden| candidate.eq_ignore_ascii_case(hidden))
        })
    {
        return false;
    }
    if let Some(kind) = filters.kind.as_deref() {
        if doc.field("kind") != Some(kind) {
            return false;
        }
    }
    if let Some(tag) = filters.tag.as_deref() {
        if !document_tags(doc)
            .iter()
            .any(|candidate| candidate.eq_ignore_ascii_case(tag))
        {
            return false;
        }
    }
    if let Some(priority) = filters.priority.as_deref() {
        if normalize_filter_value(doc.field("priority").unwrap_or("")) != priority {
            return false;
        }
    }
    !(filters.delivered_untriaged && !is_delivered_untriaged(doc))
}

pub(super) fn is_delivered_untriaged(doc: &Document) -> bool {
    normalize_filter_value(&document_state_label(doc)) == "in-progress"
        && accord_status(doc).is_some_and(|status| normalized_accord_status(status) == "delivered")
}

/// Kinds present on active Board Tasks, in protocol order.
pub(super) fn board_filter_kinds(docs: &[Document]) -> Vec<String> {
    let present = docs
        .iter()
        .filter(|doc| is_board_visible_doc(doc))
        .filter_map(|doc| doc.field("kind"))
        .collect::<BTreeSet<_>>();
    crate::protocol::document::TASK_KINDS
        .iter()
        .filter(|kind| present.contains(**kind))
        .map(|kind| kind.to_string())
        .collect()
}

pub(super) fn board_filter_tags(docs: &[Document]) -> Vec<String> {
    let mut tags = BTreeSet::new();
    for doc in docs.iter().filter(|doc| is_board_visible_doc(doc)) {
        for tag in document_tags(doc) {
            tags.insert(tag);
        }
    }
    tags.into_iter().collect()
}

pub(super) fn board_filter_priorities(docs: &[Document]) -> Vec<String> {
    let mut priorities = docs
        .iter()
        .filter(|doc| is_board_visible_doc(doc))
        .filter_map(|doc| {
            let priority = normalize_filter_value(doc.field("priority").unwrap_or(""));
            if priority.is_empty() || priority == "-" || priority == "none" {
                None
            } else {
                Some(priority)
            }
        })
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    priorities.sort_by_key(|priority| priority_filter_sort_key(priority));
    priorities
}

pub(super) fn priority_filter_sort_key(priority: &str) -> (usize, String) {
    let rank = match priority {
        "critical" | "urgent" => 0,
        "high" => 1,
        "medium" | "med" => 2,
        "low" => 3,
        _ => 4,
    };
    (rank, priority.to_string())
}

pub(super) fn document_tags(doc: &Document) -> Vec<String> {
    doc.field("tags")
        .map(|tags| format_inline_list(tags, ""))
        .unwrap_or_default()
        .into_iter()
        .map(|tag| normalize_filter_value(&tag))
        .filter(|tag| !tag.is_empty())
        .collect()
}

pub(super) fn normalize_filter_value(value: &str) -> String {
    value.trim().trim_start_matches('#').to_ascii_lowercase()
}

pub(super) fn status_chip(status: &str, theme: &TuiTheme) -> String {
    chip_text(&status.trim().replace('_', "-").to_uppercase(), theme)
}

pub(super) fn chip_text(label: &str, theme: &TuiTheme) -> String {
    theme.badge_label(label)
}

pub(super) const INLINE_PREVIEW_MAX_LINES: usize = 25;
pub(super) const BOARD_LIST_HIGHLIGHT_SYMBOL_WIDTH: u16 = 2;

pub(super) fn inline_preview_line_limit_for_area(area: Rect) -> usize {
    area.height.saturating_sub(2).saturating_sub(1) as usize
}

pub(super) fn inline_preview_height_with_context(
    doc: &Document,
    relationship_context: &BoardRelationshipContext,
    content_width: usize,
    preview_line_limit: usize,
) -> u16 {
    inline_preview_lines_for_doc_with_context(
        doc,
        &TuiTheme::default_dark(),
        relationship_context,
        content_width,
        preview_line_limit,
    )
    .len() as u16
}

pub(super) fn inline_preview_lines_for_doc_with_context(
    doc: &Document,
    theme: &TuiTheme,
    relationship_context: &BoardRelationshipContext,
    content_width: usize,
    preview_line_limit: usize,
) -> Vec<Line<'static>> {
    let max_lines = preview_line_limit.min(INLINE_PREVIEW_MAX_LINES);
    if max_lines == 0 {
        return Vec::new();
    }

    let footer_lines = max_lines.min(2);
    let content_limit = max_lines.saturating_sub(footer_lines);
    let files = doc
        .field("relatedFiles")
        .map(|files| format_inline_list(files, ""))
        .unwrap_or_default();
    let subtasks = board_subtasks(doc);
    let checklist_progress = subtask_progress(doc);
    let relationship_lines = inline_relationship_preview_lines(relationship_context, theme);
    let mut trailing_sections = validation_inline_preview_sections(doc, theme, content_width);
    trailing_sections.extend(inline_preview_list_section(
        "Files",
        files,
        theme,
        content_width,
    ));
    trailing_sections.extend(inline_preview_subtasks_section(
        subtasks,
        checklist_progress,
        theme,
    ));

    let mut content_lines = Vec::new();
    if let Some(tags) = doc.field("tags") {
        let tags = format_hash_list(tags);
        content_lines.extend(inline_preview_key_value(
            "Tags",
            &tags,
            theme,
            content_width,
        ));
        content_lines.push(Line::from(""));
    }

    if !relationship_lines.is_empty() {
        content_lines.extend(relationship_lines);
        content_lines.push(Line::from(""));
    }

    if content_lines.len() < content_limit {
        let (summary_label, summary_text) = inline_preview_summary(doc);
        let reserved = content_lines
            .len()
            .saturating_add(1)
            .saturating_add(trailing_sections.len());
        let summary_capacity = content_limit
            .saturating_sub(reserved)
            .clamp(1, INLINE_PREVIEW_MAX_LINES);
        content_lines.push(inline_preview_heading(summary_label, theme));
        content_lines.extend(inline_preview_markdownish(
            &summary_text,
            theme,
            content_width,
            summary_capacity,
        ));
    }

    content_lines.extend(trailing_sections);
    let overflow = content_lines.len() > content_limit;
    if overflow {
        content_lines.truncate(content_limit);
        if let Some(last) = content_lines.last_mut() {
            *last = Line::from(Span::styled("   …", theme.muted_style()));
        }
    }

    let mut lines = content_lines;
    if footer_lines == 2 {
        lines.push(Line::from(""));
    }
    lines.push(Line::from(Span::styled(
        "   Enter close preview · Tab detail pane · e edit",
        theme.muted_style(),
    )));
    lines
}

pub(super) fn inline_preview_summary(doc: &Document) -> (&'static str, String) {
    if document_state_label(doc) == "validation" {
        if let Some(summary) = doc
            .field("accord.summary")
            .map(str::trim)
            .filter(|summary| !summary.is_empty())
        {
            return ("Delivery summary", summary.to_string());
        }
    }
    ("Summary", doc.body.clone())
}

pub(super) fn validation_inline_preview_sections(
    doc: &Document,
    theme: &TuiTheme,
    content_width: usize,
) -> Vec<Line<'static>> {
    if document_state_label(doc) != "validation" {
        return Vec::new();
    }

    let mut lines = Vec::new();
    lines.extend(inline_preview_list_section(
        "Validation",
        first_accord_list(doc, &["accord.validation"]),
        theme,
        content_width,
    ));
    lines.extend(inline_preview_list_section(
        "Evidence",
        first_accord_list(doc, &["accord.evidence"]),
        theme,
        content_width,
    ));
    lines.extend(inline_preview_list_section(
        "Files changed",
        first_accord_list(doc, &["accord.filesChanged"]),
        theme,
        content_width,
    ));
    lines
}

pub(super) fn inline_relationship_preview_lines(
    relationship_context: &BoardRelationshipContext,
    theme: &TuiTheme,
) -> Vec<Line<'static>> {
    let mut lines = Vec::new();
    if relationship_context.task_role == Some(TaskRole::Epic) || relationship_context.has_children()
    {
        let (heading, children_label) = match relationship_context.task_role {
            Some(TaskRole::Epic) => ("Epic", "Assignments"),
            Some(TaskRole::Task) => ("Task", "Milestones"),
            Some(TaskRole::Subtask) => ("Subtask", "Children"),
            None => ("Relationships", "Children"),
        };
        lines.push(inline_preview_heading(heading, theme));
        if relationship_context.has_children() {
            lines.push(Line::from(vec![
                Span::styled(format!("   {children_label}: "), theme.label_style()),
                Span::styled(
                    relationship_detail_summary(relationship_context),
                    theme.text_style(),
                ),
            ]));
            for child in relationship_context
                .active_children
                .iter()
                .chain(relationship_context.completed_children.iter())
                .take(8)
            {
                lines.push(Line::from(vec![
                    Span::styled(
                        format!("   • {} ", display_state_label(&child.state)),
                        theme.muted_style(),
                    ),
                    Span::styled(child.title.clone(), theme.text_style()),
                    Span::styled(format!(" ({})", child.id), theme.muted_style()),
                ]));
            }
        } else {
            lines.push(Line::from(Span::styled(
                "   No linked children yet. Set parentId on child tasks to attach them.",
                theme.muted_style(),
            )));
        }
    }

    if relationship_context.has_parent() {
        if !lines.is_empty() {
            lines.push(Line::from(""));
        }
        lines.push(inline_preview_heading("Relationship", theme));
        if relationship_context.parent_missing {
            let parent_id = relationship_context
                .parent_id
                .as_deref()
                .unwrap_or("unknown");
            lines.push(Line::from(vec![
                Span::styled("   Missing parent: ", theme.label_style()),
                Span::styled(
                    parent_id.to_string(),
                    theme.status_style(StatusTone::Warning),
                ),
            ]));
        } else if let Some(parent_id) = relationship_context.parent_id.as_deref() {
            let parent_title = relationship_context
                .parent_title
                .as_deref()
                .unwrap_or("untitled parent");
            let label = match relationship_context.parent_relationship {
                Some(ParentRelationship::EpicTask) => "   Task of Epic: ",
                Some(ParentRelationship::Subtask) => "   Subtask of: ",
                Some(ParentRelationship::Parent) | None => "   Parent: ",
            };
            lines.push(Line::from(vec![
                Span::styled(label, theme.label_style()),
                Span::styled(parent_title.to_string(), theme.text_style()),
                Span::styled(format!(" ({parent_id})"), theme.muted_style()),
            ]));
        }
    }
    lines
}

pub(super) fn inline_preview_heading(label: &str, theme: &TuiTheme) -> Line<'static> {
    Line::from(Span::styled(format!("   {label}"), theme.label_style()))
}

pub(super) fn inline_preview_key_value(
    label: &str,
    value: &str,
    theme: &TuiTheme,
    content_width: usize,
) -> Vec<Line<'static>> {
    let prefix = format!("   {label}: ");
    let value_width = content_width.saturating_sub(text_width(&prefix)).max(12);
    let wrapped = wrap_words(value, value_width);
    wrapped
        .into_iter()
        .enumerate()
        .map(|(index, chunk)| {
            if index == 0 {
                Line::from(vec![
                    Span::styled(prefix.clone(), theme.label_style()),
                    Span::styled(chunk, theme.text_style()),
                ])
            } else {
                Line::from(vec![
                    Span::raw(" ".repeat(text_width(&prefix))),
                    Span::styled(chunk, theme.text_style()),
                ])
            }
        })
        .collect()
}

pub(super) fn inline_preview_markdownish(
    value: &str,
    theme: &TuiTheme,
    content_width: usize,
    max_lines: usize,
) -> Vec<Line<'static>> {
    if max_lines == 0 {
        return Vec::new();
    }

    let indent = "   ";
    let value_width = content_width.saturating_sub(text_width(indent)).max(24);
    let mut raw_lines = preview_markdownish_wrapped_lines(value, value_width);
    if raw_lines.len() > max_lines {
        raw_lines.truncate(max_lines);
        if let Some(last) = raw_lines.last_mut() {
            *last = append_preview_ellipsis(last, value_width);
        }
    }

    raw_lines
        .into_iter()
        .map(|line| {
            if line.is_empty() {
                Line::from("")
            } else {
                markdownish_line(&format!("{indent}{line}"), theme)
            }
        })
        .collect()
}

pub(super) fn preview_markdownish_wrapped_lines(value: &str, width: usize) -> Vec<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return vec!["(no body text)".to_string()];
    }

    let mut lines = Vec::new();
    for raw_line in trimmed.lines() {
        let line = raw_line.trim_end();
        if line.trim().is_empty() {
            lines.push(String::new());
        } else {
            lines.extend(wrap_preview_markdownish_line(line, width));
        }
    }
    lines
}

pub(super) fn wrap_preview_markdownish_line(line: &str, width: usize) -> Vec<String> {
    let width = width.max(12);
    let trimmed = line.trim_start();
    let leading = &line[..line.len() - trimmed.len()];

    if markdown_table_like_line(trimmed) {
        return vec![truncate(line, width)];
    }

    if let Some((marker, content)) = markdown_list_source_parts(trimmed) {
        let prefix = format!("{leading}{marker}");
        let value_width = width.saturating_sub(text_width(&prefix)).max(12);
        return wrap_words(content, value_width)
            .into_iter()
            .enumerate()
            .map(|(index, chunk)| {
                if index == 0 {
                    format!("{prefix}{chunk}")
                } else {
                    format!("{}{chunk}", " ".repeat(text_width(&prefix)))
                }
            })
            .collect();
    }

    if let Some(content) = trimmed
        .strip_prefix("> ")
        .or_else(|| trimmed.strip_prefix('>'))
    {
        let prefix = format!("{leading}> ");
        let value_width = width.saturating_sub(text_width(&prefix)).max(12);
        return wrap_words(content, value_width)
            .into_iter()
            .enumerate()
            .map(|(index, chunk)| {
                if index == 0 {
                    format!("{prefix}{chunk}")
                } else {
                    format!("{}{chunk}", " ".repeat(text_width(&prefix)))
                }
            })
            .collect();
    }

    wrap_words(line, width)
}

pub(super) fn markdown_list_source_parts(trimmed: &str) -> Option<(&str, &str)> {
    for marker in [
        "- [ ] ", "* [ ] ", "+ [ ] ", "- [x] ", "* [x] ", "+ [x] ", "- [X] ", "* [X] ", "+ [X] ",
        "- ", "* ", "+ ",
    ] {
        if let Some(content) = trimmed.strip_prefix(marker) {
            return Some((&trimmed[..marker.len()], content));
        }
    }

    let digit_count = trimmed
        .as_bytes()
        .iter()
        .take_while(|byte| byte.is_ascii_digit())
        .count();
    if digit_count == 0 || digit_count + 2 > trimmed.len() {
        return None;
    }
    let suffix = &trimmed[digit_count..];
    if suffix.starts_with(". ") || suffix.starts_with(") ") {
        Some((&trimmed[..digit_count + 2], &trimmed[digit_count + 2..]))
    } else {
        None
    }
}

pub(super) fn markdown_table_like_line(trimmed: &str) -> bool {
    let pipe_count = trimmed.chars().filter(|ch| *ch == '|').count();
    pipe_count >= 2 || trimmed.starts_with('|') || trimmed.ends_with('|')
}

pub(super) fn append_preview_ellipsis(line: &str, width: usize) -> String {
    let width = width.max(1);
    let char_count = line.chars().count();
    if char_count + 2 <= width {
        format!("{line} …")
    } else {
        let mut truncated = line
            .chars()
            .take(width.saturating_sub(1))
            .collect::<String>();
        truncated.push('…');
        truncated
    }
}

pub(super) fn inline_preview_list_section(
    label: &str,
    values: Vec<String>,
    theme: &TuiTheme,
    content_width: usize,
) -> Vec<Line<'static>> {
    if values.is_empty() {
        return Vec::new();
    }

    let total = values.len();
    let max_items = 4;
    let mut lines = vec![Line::from(""), inline_preview_heading(label, theme)];
    for value in values.into_iter().take(max_items) {
        lines.extend(inline_preview_bullet_value(&value, theme, content_width));
    }
    if total > max_items {
        lines.push(Line::from(Span::styled(
            format!("   … {} more", total - max_items),
            theme.muted_style(),
        )));
    }
    lines
}

pub(super) fn inline_preview_bullet_value(
    value: &str,
    theme: &TuiTheme,
    content_width: usize,
) -> Vec<Line<'static>> {
    let prefix = "   • ";
    let value_width = content_width.saturating_sub(text_width(prefix)).max(12);
    wrap_words(value, value_width)
        .into_iter()
        .enumerate()
        .map(|(index, chunk)| {
            if index == 0 {
                Line::from(vec![
                    Span::styled(prefix.to_string(), theme.muted_style()),
                    Span::styled(chunk, theme.text_style()),
                ])
            } else {
                Line::from(vec![
                    Span::raw(" ".repeat(text_width(prefix))),
                    Span::styled(chunk, theme.text_style()),
                ])
            }
        })
        .collect()
}

pub(super) fn inline_preview_subtasks_section(
    subtasks: Vec<BoardSubtask>,
    checklist_progress: Option<(usize, usize)>,
    theme: &TuiTheme,
) -> Vec<Line<'static>> {
    if subtasks.is_empty() {
        return Vec::new();
    }

    let (completed, total) = checklist_progress.unwrap_or((0, subtasks.len()));
    let mut lines = vec![
        Line::from(""),
        inline_preview_heading(&format!("Checklist {completed}/{total}"), theme),
    ];
    for subtask in subtasks {
        let marker = if subtask.completed { "[x]" } else { "[ ]" };
        lines.push(Line::from(vec![
            Span::styled(format!("   {marker} "), theme.muted_style()),
            Span::styled(subtask.title, theme.text_style()),
        ]));
    }
    lines
}

pub(super) fn format_hash_list(value: &str) -> String {
    format_inline_list(value, "#").join(" ")
}

pub(super) fn format_inline_list(value: &str, prefix: &str) -> Vec<String> {
    let trimmed = value.trim();
    let values = if trimmed.starts_with('[') && trimmed.ends_with(']') {
        trimmed
            .trim_start_matches('[')
            .trim_end_matches(']')
            .split(',')
            .map(clean_inline_list_item)
            .filter(|item| !item.is_empty())
            .collect::<Vec<_>>()
    } else {
        trimmed
            .split(',')
            .map(clean_inline_list_item)
            .filter(|item| !item.is_empty())
            .collect::<Vec<_>>()
    };

    if values.is_empty() {
        vec![trimmed.to_string()]
    } else {
        values
            .into_iter()
            .map(|item| format!("{prefix}{item}"))
            .collect()
    }
}

pub(super) fn clean_inline_list_item(value: &str) -> String {
    value
        .trim()
        .trim_matches('"')
        .trim_matches('\'')
        .trim()
        .to_string()
}

pub(super) fn wrap_words(value: &str, width: usize) -> Vec<String> {
    let width = width.max(12);
    let mut lines = Vec::new();
    let mut current = String::new();
    for word in value.split_whitespace() {
        let separator = usize::from(!current.is_empty());
        if !current.is_empty() && text_width(&current) + separator + text_width(word) > width {
            lines.push(current);
            current = String::new();
        }
        if !current.is_empty() {
            current.push(' ');
        }
        current.push_str(word);
    }
    if current.is_empty() {
        lines.push(String::new());
    } else {
        lines.push(current);
    }
    lines
}

pub(super) fn board_should_surface_accord_status(status: &str, theme: &TuiTheme) -> bool {
    let normalized = normalized_accord_status(status);
    matches!(
        normalized.as_str(),
        "delivered" | "accepted" | "rework" | "blocked" | "failed"
    ) && !theme.badge_disabled("accord")
        && !theme.badge_disabled(&normalized)
        && !theme.badge_disabled(&format!("accord:{normalized}"))
}

pub(super) fn validation_visual_chip(
    doc: &Document,
    theme: &TuiTheme,
) -> Option<(String, StatusTone)> {
    if document_state_label(doc) != "validation"
        || theme.badge_disabled("visual")
        || theme.badge_disabled("tag:visual")
        || theme.badge_disabled("validation:visual")
    {
        return None;
    }
    let tags = document_tags(doc);
    tags.iter()
        .any(|tag| {
            ["visual", "ui", "ux"]
                .iter()
                .any(|expected| tag_matches(tag, expected))
        })
        .then(|| configured_or_default_tag_chip("visual", "VISUAL", StatusTone::Accent, theme))
}

#[derive(Debug, Clone)]
pub(super) struct BoardSubtask {
    pub(super) title: String,
    pub(super) completed: bool,
}

pub(super) fn board_subtasks(doc: &Document) -> Vec<BoardSubtask> {
    let mut by_index: BTreeMap<usize, BoardSubtask> = BTreeMap::new();
    for (key, value) in &doc.fields {
        let Some(rest) = key.strip_prefix("subtasks.") else {
            continue;
        };
        let Some((index, field)) = rest.split_once('.') else {
            continue;
        };
        let Ok(index) = index.parse::<usize>() else {
            continue;
        };
        let entry = by_index.entry(index).or_insert_with(|| BoardSubtask {
            title: format!("subtask {}", index + 1),
            completed: false,
        });
        match field {
            "title" => entry.title = value.to_string(),
            "completed" => entry.completed = is_completed_value(value),
            _ => {}
        }
    }
    by_index.into_values().collect()
}

pub(super) fn is_completed_value(value: &str) -> bool {
    matches!(
        value.trim().to_ascii_lowercase().as_str(),
        "true" | "yes" | "done" | "1"
    )
}

pub(super) fn subtask_progress(doc: &Document) -> Option<(usize, usize)> {
    let subtasks = board_subtasks(doc);
    let total = subtasks.len();
    let completed = subtasks.iter().filter(|subtask| subtask.completed).count();
    (total > 0).then_some((completed, total))
}

pub(super) fn text_width(value: &str) -> usize {
    value.chars().count()
}

#[cfg(test)]
pub(super) fn detail_lines_for_doc(doc: &Document, theme: &TuiTheme) -> Vec<Line<'static>> {
    detail_lines_for_doc_with_context(doc, theme, &BoardRelationshipContext::default())
}

pub(super) fn detail_lines_for_doc_with_context(
    doc: &Document,
    theme: &TuiTheme,
    relationship_context: &BoardRelationshipContext,
) -> Vec<Line<'static>> {
    let mut lines = Vec::new();
    lines.push(Line::from(vec![
        Span::styled("Title: ", theme.label_style()),
        Span::styled(doc.title().to_string(), theme.text_style()),
    ]));
    lines.push(detail_field_line("ID", doc.id(), theme));
    lines.push(detail_field_line("Type", doc.doc_type(), theme));
    push_optional_detail_line(&mut lines, "Kind", doc.field("kind"), theme);
    if let Some(role) = relationship_context.task_role {
        lines.push(detail_field_line("Role", role.as_str(), theme));
    }
    push_optional_detail_line(&mut lines, "State", doc.field("state"), theme);
    push_optional_detail_line(&mut lines, "Priority", doc.field("priority"), theme);
    push_optional_detail_line(&mut lines, "Effort", doc.field("effort"), theme);
    push_optional_detail_line(&mut lines, "Assignee", doc.field("assignee"), theme);
    push_optional_detail_line(&mut lines, "Due", doc.field("dueDate"), theme);
    push_optional_detail_line(&mut lines, "Tags", doc.field("tags"), theme);
    push_optional_detail_list_line(&mut lines, "References", doc.values("references"), theme);
    if let Some(parent_id) = relationship_context.parent_id.as_deref() {
        let parent = relationship_context
            .parent_title
            .as_deref()
            .map(|title| format!("{title} ({parent_id})"))
            .unwrap_or_else(|| format!("missing parent {parent_id}"));
        let label = relationship_context
            .parent_relationship
            .map(ParentRelationship::human_label)
            .unwrap_or("Parent");
        lines.push(detail_field_line(label, &parent, theme));
    }
    if let Some(error) = relationship_context.hierarchy_error.as_deref() {
        lines.push(detail_field_line("Hierarchy error", error, theme));
    }
    if relationship_context.has_children() {
        let label = match relationship_context.task_role {
            Some(TaskRole::Epic) => "Assignments",
            Some(TaskRole::Task) => "Milestones",
            _ => "Children",
        };
        lines.push(detail_field_line(
            label,
            &relationship_detail_summary(relationship_context),
            theme,
        ));
        let hints = relationship_context.hints();
        lines.push(detail_field_line(
            if relationship_context.task_role == Some(TaskRole::Task) {
                "Milestone progress"
            } else {
                "Assignment progress"
            },
            &format!(
                "{} active · {} archived in Logs · {} total",
                hints.active_children,
                hints.completed_children,
                hints.total_children()
            ),
            theme,
        ));
    }
    push_optional_detail_line(&mut lines, "Accord", accord_status(doc), theme);
    if let Some(counts) = relationship_context.accord_counts {
        lines.push(detail_field_line(
            "Attempts",
            &counts.attempt_count.to_string(),
            theme,
        ));
        lines.push(detail_field_line(
            "Reworks",
            &counts.rework_count.to_string(),
            theme,
        ));
        lines.push(detail_field_line(
            "Discarded",
            &counts.discarded_count.to_string(),
            theme,
        ));
    }
    push_optional_detail_line(&mut lines, "Updated", doc.field("updatedAt"), theme);
    lines.push(detail_field_line("Path", &display_path(&doc.path), theme));
    push_board_accord_detail_section(&mut lines, doc, theme);
    lines.push(Line::from(""));
    lines.push(detail_section_heading("Body", theme));
    if doc.body.trim().is_empty() {
        lines.push(Line::from(Span::styled("(empty)", theme.muted_style())));
    } else {
        lines.extend(markdownish_lines(&doc.body, theme));
    }
    lines
}

pub(super) fn push_board_accord_detail_section(
    lines: &mut Vec<Line<'static>>,
    doc: &Document,
    theme: &TuiTheme,
) {
    if doc.doc_type() != "task" {
        return;
    }

    let status = accord_status(doc).unwrap_or("missing").trim();
    let status = if status.is_empty() { "missing" } else { status };

    lines.push(Line::from(""));
    lines.push(detail_section_heading("Accord", theme));
    lines.push(detail_status_line(
        "Status",
        status,
        accord_detail_status_style(status, theme),
        theme,
    ));
    if let Some(warning) = accord::state_divergence_warning(doc) {
        let warning_style = theme.status_style(StatusTone::Warning);
        lines.push(Line::from(vec![
            Span::styled("Warning: ", warning_style.add_modifier(Modifier::BOLD)),
            Span::styled(warning, warning_style),
        ]));
    }
    lines.push(detail_field_line(
        "Signal",
        accord_state_signal(status),
        theme,
    ));
    push_optional_detail_list_line(
        lines,
        "Acceptance",
        first_accord_list(doc, &["accord.acceptance"]),
        theme,
    );
    push_optional_detail_list_line(
        lines,
        "Blockers",
        doc.field("blockers")
            .map(parse_field_values)
            .unwrap_or_default(),
        theme,
    );
    push_optional_detail_line(lines, "Claimed", doc.field("accord.claimedAt"), theme);
    push_optional_detail_line(lines, "Delivered", doc.field("accord.deliveredAt"), theme);
    push_optional_detail_list_line(
        lines,
        "Deliverables",
        first_accord_list(doc, &["accord.deliverables"]),
        theme,
    );
    push_optional_detail_list_line(
        lines,
        "Validation",
        first_accord_list(doc, &["accord.validation"]),
        theme,
    );
    push_optional_detail_list_line(
        lines,
        "Constraints",
        first_accord_list(doc, &["accord.constraints"]),
        theme,
    );
    push_optional_detail_line(lines, "Summary", doc.field("accord.summary"), theme);
    push_optional_detail_list_line(
        lines,
        "Evidence",
        first_accord_list(doc, &["accord.evidence"]),
        theme,
    );
    push_optional_detail_list_line(
        lines,
        "Files changed",
        first_accord_list(doc, &["accord.filesChanged"]),
        theme,
    );
    push_optional_detail_line(lines, "Reviewer", doc.field("accord.reviewer"), theme);
    push_optional_detail_line(lines, "Note", doc.field("accord.note"), theme);
    push_optional_detail_line(lines, "Reason", doc.field("accord.reason"), theme);
    push_optional_detail_line(
        lines,
        "Accord updated",
        doc.field("accord.updatedAt"),
        theme,
    );
    lines.push(detail_field_line("Next", accord_next_action(status), theme));
    lines.push(Line::from(vec![
        Span::styled("CLI hint: ", theme.label_style()),
        Span::styled(accord_cli_hint(doc.id(), status), theme.text_style()),
    ]));
    if document_state_label(doc) == "validation" {
        lines.push(Line::from(Span::styled(
            "Board Validation: v opens human accept/rework; a opens ordinary Task actions; e edits the task.",
            theme.muted_style(),
        )));
    } else {
        lines.push(Line::from(Span::styled(
            "Board actions: a opens native claim/deliver/block/resume/complete actions; v remains exceptional human review.",
            theme.muted_style(),
        )));
    }
}

pub(super) fn detail_field_line(label: &str, value: &str, theme: &TuiTheme) -> Line<'static> {
    Line::from(vec![
        Span::styled(format!("{label}: "), theme.label_style()),
        Span::styled(value.to_string(), theme.text_style()),
    ])
}

pub(super) fn detail_status_line(
    label: &str,
    value: &str,
    style: Style,
    theme: &TuiTheme,
) -> Line<'static> {
    Line::from(vec![
        Span::styled(format!("{label}: "), theme.label_style()),
        Span::styled(value.to_string(), style),
    ])
}

pub(super) fn detail_section_heading(label: &str, theme: &TuiTheme) -> Line<'static> {
    Line::from(Span::styled(
        label.to_string(),
        theme
            .markdown_heading_style()
            .add_modifier(Modifier::UNDERLINED),
    ))
}

pub(super) fn push_optional_detail_line(
    lines: &mut Vec<Line<'static>>,
    label: &str,
    value: Option<&str>,
    theme: &TuiTheme,
) {
    if let Some(value) = value.filter(|value| !value.trim().is_empty()) {
        lines.push(detail_field_line(label, value, theme));
    }
}

pub(super) fn push_optional_detail_list_line(
    lines: &mut Vec<Line<'static>>,
    label: &str,
    values: Vec<String>,
    theme: &TuiTheme,
) {
    if !values.is_empty() {
        lines.push(detail_field_line(label, &values.join(", "), theme));
    }
}

pub(super) fn first_accord_list(doc: &Document, keys: &[&str]) -> Vec<String> {
    keys.iter()
        .filter_map(|key| doc.field(key).map(parse_field_values))
        .find(|values| !values.is_empty())
        .unwrap_or_default()
}

pub(super) fn accord_detail_status_style(status: &str, theme: &TuiTheme) -> Style {
    if normalized_accord_status(status) == "missing" {
        theme.muted_style()
    } else {
        theme.accord_style(status).add_modifier(Modifier::BOLD)
    }
}

pub(super) fn accord_state_signal(status: &str) -> &'static str {
    match normalized_accord_status(status).as_str() {
        "ready" => "Legacy ready: treat as unclaimed and claim when an owner is known.",
        "claimed" => "Claimed: an owner is actively working the accord.",
        "delivered" => {
            "Delivered: inspect summary/evidence, then complete or request human Validation."
        }
        "accepted" => {
            "Accepted: accord review passed; the Task is ready for routine completion/archive."
        }
        "rework" => "Rework: changes were requested before the accord can be accepted.",
        "blocked" => "Blocked: work cannot proceed until the recorded reason is resolved.",
        "failed" => "Failed: the accord attempt ended unsuccessfully and needs review.",
        "missing" | "" => "Missing: no accord metadata is recorded for this task yet.",
        _ => "Unknown: inspect the raw task before changing accord state.",
    }
}

pub(super) fn accord_next_action(status: &str) -> &'static str {
    match normalized_accord_status(status).as_str() {
        "ready" => "Legacy status: claim the accord when an owner is known.",
        "claimed" => "Deliver when complete, or block/fail with a reason if work cannot proceed.",
        "delivered" => "Complete/archive the delivery, or request human Validation.",
        "accepted" => "Complete/archive the Task when it is ready to leave the Board.",
        "rework" => "Apply requested changes, then deliver again with a fresh summary.",
        "blocked" => "Resume when the blocker is resolved, or fail if the work is unrecoverable.",
        "failed" => "Review the failure and claim again if retrying the work.",
        "missing" | "" => "Claim the accord when an owner is known.",
        _ => "Inspect current metadata before choosing the next accord action.",
    }
}

pub(super) fn accord_cli_hint(id: &str, status: &str) -> String {
    match normalized_accord_status(status).as_str() {
        "ready" => format!("tandem accord claim {id} --assignee <name>"),
        "claimed" => format!(
            "tandem accord deliver {id} --summary <text> --evidence <text> [--file-changed <path>]"
        ),
        "delivered" => {
            format!("tandem complete {id} OR tandem review {id} --note <text> [--criterion <text>]")
        }
        "accepted" => format!("tandem complete {id}"),
        "rework" => format!("tandem accord deliver {id} --summary <text> --evidence <text>"),
        "blocked" => format!("tandem accord resume {id} OR tandem accord fail {id} --note <text>"),
        "failed" => format!("tandem accord claim {id} --assignee <name>"),
        "missing" | "" => format!("tandem accord claim {id} --assignee <name>"),
        _ => format!("tandem show {id}  # inspect accord metadata before mutating"),
    }
}

pub(super) fn normalized_accord_status(status: &str) -> String {
    status.trim().to_ascii_lowercase().replace('_', "-")
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::env;
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::time::{SystemTime, UNIX_EPOCH};

    use ratatui::{backend::TestBackend, Terminal};

    use super::*;

    fn task_doc_with_references(id: &str, references: Option<&str>) -> Document {
        let mut fields = HashMap::new();
        fields.insert("id".to_string(), id.to_string());
        fields.insert("type".to_string(), "task".to_string());
        fields.insert("title".to_string(), format!("Task {id}"));
        fields.insert("state".to_string(), "todo".to_string());
        if let Some(references) = references {
            fields.insert("references".to_string(), references.to_string());
        }
        Document::new(
            PathBuf::from(format!("{id}.md")),
            DocumentLocation::Board,
            fields,
            String::new(),
        )
    }

    fn line_text(line: &Line<'_>) -> String {
        line.spans
            .iter()
            .map(|span| span.content.as_ref())
            .collect()
    }

    fn unique_test_dir(prefix: &str) -> PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        env::temp_dir().join(format!("{prefix}-{}-{nonce}", std::process::id()))
    }

    fn initialized_workspace(root: &Path) -> TandemProject {
        TandemProject::initialize(
            root,
            &crate::protocol::config::default_project_config(
                "Reference wrap test",
                "test-workspace",
            ),
        )
        .unwrap()
    }

    // Inner detail-pane rows without the surrounding border columns, so wrapped
    // content can be reconstructed across lines.
    fn detail_inner_rows(terminal: &Terminal<TestBackend>) -> Vec<String> {
        let buffer = terminal.backend().buffer();
        let area = *buffer.area();
        let width = area.width as usize;
        let content = buffer.content();
        (1..area.height.saturating_sub(1) as usize)
            .map(|y| {
                (1..width.saturating_sub(1))
                    .map(|x| content[y * width + x].symbol())
                    .collect::<String>()
            })
            .collect()
    }

    #[test]
    fn board_detail_renders_reference_ids_and_urls() {
        let theme = TuiTheme::default_dark();
        let doc = task_doc_with_references(
            "task-30",
            Some("[\"task-29\", \"https://github.com/Algorant/tandem/issues/30\"]"),
        );
        let lines = detail_lines_for_doc(&doc, &theme);
        let references = lines
            .iter()
            .find(|line| line_text(line).starts_with("References:"))
            .expect("References row should render");
        assert_eq!(
            line_text(references),
            "References: task-29, https://github.com/Algorant/tandem/issues/30"
        );
        // Display-only row keeps the same label/value styling as every other detail field.
        assert_eq!(references.spans[0].style, theme.label_style());
        assert_eq!(references.spans[1].style, theme.text_style());
    }

    #[test]
    fn board_detail_omits_references_row_when_absent() {
        let theme = TuiTheme::default_dark();
        for doc in [
            task_doc_with_references("task-31", None),
            task_doc_with_references("task-32", Some("[]")),
        ] {
            let texts = detail_lines_for_doc(&doc, &theme)
                .iter()
                .map(line_text)
                .collect::<Vec<_>>();
            assert!(
                !texts.iter().any(|text| text.starts_with("References:")),
                "unexpected References row for {}",
                doc.id()
            );
        }
    }

    #[test]
    fn board_detail_wraps_long_reference_url() {
        let url = "https://github.com/Algorant/tandem/issues/30?plain=1#board-detail-references-row-wrapping-check-and-full-survival";
        let root = unique_test_dir("tandem-tui-reference-wrap");
        let workspace = initialized_workspace(&root);
        fs::write(
            workspace.tasks_dir.join("task-33.md"),
            format!(
                "---\nid: task-33\ntype: task\ntitle: Wrapped reference\nstate: todo\naccord:\n  status: ready\n  acceptance: [\"Reference URL renders in full\"]\nreferences: [\"{url}\"]\n---\n"
            ),
        )
        .unwrap();

        let mut app = TuiApp::load(workspace).unwrap();
        app.selected_view = 0;
        app.clamp_selection();
        let mut terminal = Terminal::new(TestBackend::new(46, 24)).unwrap();
        terminal
            .draw(|frame| app.draw_detail(frame, frame.area()))
            .unwrap();

        let rows = detail_inner_rows(&terminal);
        let reconstructed = rows
            .join("")
            .chars()
            .filter(|character| !character.is_whitespace())
            .collect::<String>();
        assert!(
            reconstructed.contains(url),
            "wrapped URL did not survive across rendered lines: {rows:?}"
        );
        assert!(
            !rows.iter().any(|row| row.contains(url)),
            "long URL was not wrapped within the detail pane: {rows:?}"
        );

        fs::remove_dir_all(root).unwrap();
    }
}
