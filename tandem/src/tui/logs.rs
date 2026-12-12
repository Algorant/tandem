use std::collections::BTreeMap;

use ratatui::style::Modifier;
use ratatui::text::{Line, Span};
use ratatui::widgets::ListItem;

use crate::project::{
    display_path, ProjectHierarchy as HierarchyIndex, StoredDocument as Document, TandemProject,
};
use crate::protocol::accord::status as accord_status;
use crate::protocol::document::parse_field_values;
use crate::protocol::workflow::{
    archive_timestamp, compare_recency_desc, resolution_files_changed, resolution_note,
    resolution_outcome, resolution_reviewer,
};

use super::{is_canceled_log, markdownish_lines, StatusTone, TuiTheme};

#[derive(Debug, Clone)]
pub(super) struct LogEvent {
    pub(super) ts: String,
    pub(super) event: String,
    pub(super) summary: String,
    pub(super) disposition: Option<String>,
}

pub(super) type LogEventsById = BTreeMap<String, Vec<LogEvent>>;

#[derive(Debug, Clone)]
pub(super) struct LogLoad {
    pub(super) docs: Vec<Document>,
    pub(super) warnings: Vec<String>,
}

pub(super) fn load_logs(project: &TandemProject) -> LogLoad {
    let mut warnings = Vec::new();
    let mut docs = project.read_log_documents_tolerant(&mut warnings);
    sort_logs_by_recency(&mut docs);
    LogLoad { docs, warnings }
}

pub(super) fn sort_logs_by_recency(docs: &mut [Document]) {
    docs.sort_by(|a, b| compare_recency_desc(a, b, &["archivedAt", "completedAt"]));
}

pub(super) fn load_log_events(project: &TandemProject) -> (LogEventsById, Vec<String>) {
    let mut warnings = Vec::new();
    let mut events = LogEventsById::new();
    for event in project.read_events_tolerant(&mut warnings) {
        let _identity = event.actor.as_deref().zip(event.seq);
        events.entry(event.id).or_default().push(LogEvent {
            ts: event.ts,
            event: event.event,
            summary: event_summary(event.summary.as_deref(), event.data.as_ref()),
            disposition: event
                .data
                .as_ref()
                .and_then(|data| data.get("disposition"))
                .and_then(serde_json::Value::as_str)
                .map(str::to_string),
        });
    }
    for item_events in events.values_mut() {
        item_events.sort_by(|a, b| a.ts.cmp(&b.ts).then_with(|| a.event.cmp(&b.event)));
    }
    (events, warnings)
}

pub(super) fn accord_counts(events: &[LogEvent]) -> crate::app::accord::AccordCounts {
    let mut counts = crate::app::accord::AccordCounts::default();
    for event in events {
        match event.event.as_str() {
            "accord.claimed" => counts.attempt_count += 1,
            "accord.rework" => counts.rework_count += 1,
            "accord.released" if event.disposition.as_deref() == Some("discarded") => {
                counts.discarded_count += 1;
            }
            _ => {}
        }
    }
    counts
}

pub(super) fn filtered_log_indexes(
    logs: &[Document],
    hierarchy: Option<&HierarchyIndex>,
    query: &str,
) -> Vec<usize> {
    let query = query.trim().to_ascii_lowercase();
    if query.is_empty() {
        return (0..logs.len()).collect();
    }

    logs.iter()
        .enumerate()
        .filter(|(_, doc)| log_matches_query(doc, hierarchy, &query))
        .map(|(index, _)| index)
        .collect()
}

fn log_matches_query(doc: &Document, hierarchy: Option<&HierarchyIndex>, query: &str) -> bool {
    let mut haystack = String::new();
    haystack.push_str(doc.id());
    haystack.push('\n');
    haystack.push_str(doc.title());
    haystack.push('\n');
    haystack.push_str(resolution_note(doc).unwrap_or(""));
    haystack.push('\n');
    haystack.push_str(resolution_outcome(doc));
    haystack.push('\n');

    haystack.push('\n');
    haystack.push_str(&resolution_files_changed(doc).join("\n"));
    haystack.push('\n');
    haystack.push_str(&doc.body);
    if let Some(hierarchy) = hierarchy {
        let valid_task = doc.doc_type() != "task" || hierarchy.validate_task_hierarchy(doc).is_ok();
        if valid_task {
            if let Ok(Some(role)) = hierarchy.task_role(doc) {
                haystack.push('\n');
                haystack.push_str(role.as_str());
            }
        }
        if valid_task {
            if let Ok(Some(relationship)) = hierarchy.relationship(doc) {
                haystack.push('\n');
                haystack.push_str(relationship.as_str());
                haystack.push('\n');
                haystack.push_str(relationship.human_label());
            }
        }
        if let Some(parent_id) = doc.field("parentId") {
            haystack.push('\n');
            haystack.push_str(parent_id);
            if let Some(parent) = hierarchy.document(parent_id) {
                haystack.push('\n');
                haystack.push_str(parent.title());
            }
        }
    }
    haystack
        .to_ascii_lowercase()
        .contains(&query.to_ascii_lowercase())
}

pub(super) fn list_item_for_log(
    doc: &Document,
    hierarchy: Option<&HierarchyIndex>,
    theme: &TuiTheme,
    available_width: u16,
) -> ListItem<'static> {
    ListItem::new(line_for_log(doc, hierarchy, theme, available_width))
}

fn line_for_log(
    doc: &Document,
    hierarchy: Option<&HierarchyIndex>,
    theme: &TuiTheme,
    available_width: u16,
) -> Line<'static> {
    let title = log_row_title(doc);
    let role = hierarchy
        .and_then(|hierarchy| hierarchy.validate_task_hierarchy(doc).ok())
        .map(|role| format!("[{}] ", role.as_str().to_ascii_uppercase()))
        .unwrap_or_default();
    let outcome = if is_canceled_log(doc) {
        "[CANCELED] "
    } else {
        ""
    };
    let prefix_width =
        doc.id().chars().count() + role.chars().count() + outcome.chars().count() + 2;
    let title_width = (available_width as usize).saturating_sub(prefix_width);

    Line::from(vec![
        Span::styled(
            format!("{}  ", doc.id()),
            theme.status_style(StatusTone::Accent),
        ),
        Span::styled(role, theme.muted_style()),
        Span::styled(outcome, theme.status_style(StatusTone::Warning)),
        Span::styled(truncate_for_log(&title, title_width), theme.text_style()),
    ])
}

fn log_row_title(doc: &Document) -> String {
    let title = doc.title().trim();
    if !title.is_empty() {
        return title.to_string();
    }
    let summary = resolution_note(doc).unwrap_or("").trim();
    if !summary.is_empty() {
        return summary.to_string();
    }
    doc.doc_type().to_string()
}

pub(super) fn completed_at_compact(value: &str) -> String {
    if value == "-" || value == "unknown" || value.trim().is_empty() {
        return value.to_string();
    }
    if value.contains('T') {
        return format!(
            "{} {}",
            completed_at_date_label(value),
            completed_at_time_label(value)
        );
    }
    value.to_string()
}

fn completed_at_date_label(value: &str) -> String {
    if value == "-" || value == "unknown" || value.trim().is_empty() {
        return "-----".to_string();
    }
    if let Some((date, _)) = value.split_once('T') {
        return date.get(5..).unwrap_or(date).to_string();
    }
    value.chars().take(5).collect()
}

fn completed_at_time_label(value: &str) -> String {
    if value == "-" || value == "unknown" || value.trim().is_empty() {
        return "--:--".to_string();
    }
    if let Some((_, time)) = value.split_once('T') {
        return time
            .get(0..5)
            .unwrap_or(time)
            .trim_end_matches('Z')
            .to_string();
    }
    value.to_string()
}

pub(super) fn detail_lines_for_log(
    doc: &Document,
    hierarchy: Option<&HierarchyIndex>,
    events: &[LogEvent],
    theme: &TuiTheme,
) -> Vec<Line<'static>> {
    let mut lines = Vec::new();
    lines.push(Line::from(Span::styled(
        doc.title().to_string(),
        theme.title_style(),
    )));

    let summary = resolution_note(doc);
    let reviewer = resolution_reviewer(doc);
    if summary.is_some() || reviewer.is_some() {
        lines.push(Line::from(""));
        lines.push(section_heading(
            if is_canceled_log(doc) {
                "Cancellation"
            } else {
                "Completion"
            },
            theme,
        ));
        push_compact_optional(&mut lines, "summary", summary, theme);
        push_compact_optional(&mut lines, "reviewer", reviewer, theme);
    }

    let files = resolution_files_changed(doc);
    lines.push(Line::from(""));
    lines.push(section_heading("Files changed", theme));
    if files.is_empty() {
        lines.push(Line::from(Span::styled(
            "(none recorded)",
            theme.muted_style(),
        )));
    } else {
        for file in files {
            lines.push(Line::from(vec![
                Span::styled("- ", theme.markdown_list_style()),
                Span::styled(file, theme.text_style()),
            ]));
        }
    }

    lines.push(Line::from(""));
    lines.push(section_heading("Log reference", theme));
    lines.push(Line::from(vec![
        Span::styled(doc.id().to_string(), theme.status_style(StatusTone::Accent)),
        Span::styled(" · ", theme.muted_style()),
        Span::styled(doc.doc_type().to_string(), theme.muted_style()),
        Span::styled(
            if is_canceled_log(doc) {
                " · canceled "
            } else {
                " · completed "
            },
            theme.muted_style(),
        ),
        Span::styled(
            completed_at_compact(archive_timestamp(doc).unwrap_or("unknown")),
            theme.text_style(),
        ),
    ]));
    lines.push(Line::from(Span::styled(
        format!("path {}", display_path(&doc.path)),
        theme.muted_style(),
    )));

    if let Some(hierarchy) = hierarchy {
        let validation = if doc.doc_type() == "task" {
            hierarchy.validate_task_hierarchy(doc).map(Some)
        } else {
            Ok(None)
        };
        let role = validation.as_ref().ok().copied().flatten();
        let relationship = hierarchy.relationship(doc).ok().flatten();
        if role.is_some() || relationship.is_some() || validation.is_err() {
            lines.push(Line::from(""));
            lines.push(section_heading("Hierarchy", theme));
            if let Some(role) = role {
                push_compact_optional(&mut lines, "role", Some(role.as_str()), theme);
            }
            if let Err(error) = validation {
                push_compact_optional(&mut lines, "Hierarchy error", Some(&error.message), theme);
            } else if let (Some(relationship), Some(parent_id)) =
                (relationship, doc.field("parentId"))
            {
                let parent = hierarchy
                    .document(parent_id)
                    .map(|parent| format!("{} ({parent_id})", parent.title()))
                    .unwrap_or_else(|| format!("missing parent {parent_id}"));
                push_compact_optional(&mut lines, relationship.human_label(), Some(&parent), theme);
            }
        }
    }

    let chips = compact_metadata(doc);
    if !chips.is_empty() {
        lines.push(Line::from(""));
        lines.push(section_heading("Process metadata", theme));
        lines.push(Line::from(Span::styled(
            chips.join(" · "),
            theme.muted_style(),
        )));
    }

    append_accord_lines(&mut lines, doc, theme);
    append_accord_counts(&mut lines, events, theme);
    append_event_lines(&mut lines, events, theme);

    lines.push(Line::from(""));
    lines.push(section_heading("Body", theme));
    if doc.body.trim().is_empty() {
        lines.push(Line::from(Span::styled("(empty)", theme.muted_style())));
    } else {
        lines.extend(markdownish_lines(&doc.body, theme));
    }

    lines
}

fn section_heading(label: &str, theme: &TuiTheme) -> Line<'static> {
    Line::from(Span::styled(
        label.to_string(),
        theme
            .markdown_heading_style()
            .add_modifier(Modifier::UNDERLINED),
    ))
}

fn push_compact_optional(
    lines: &mut Vec<Line<'static>>,
    label: &str,
    value: Option<&str>,
    theme: &TuiTheme,
) {
    if let Some(value) = value.filter(|value| !value.trim().is_empty()) {
        lines.push(Line::from(vec![
            Span::styled("• ", theme.markdown_list_style()),
            Span::styled(format!("{label}: "), theme.label_style()),
            Span::styled(value.to_string(), theme.text_style()),
        ]));
    }
}

fn compact_metadata(doc: &Document) -> Vec<String> {
    let mut items = Vec::new();
    if let Some(value) = accord_status(doc).filter(|value| !value.trim().is_empty()) {
        items.push(format!("accord {value}"));
    }
    if let Some(value) = doc
        .field("priority")
        .filter(|value| !value.trim().is_empty())
    {
        items.push(format!("priority {value}"));
    }
    if let Some(value) = doc
        .field("assignee")
        .filter(|value| !value.trim().is_empty())
    {
        items.push(format!("assignee {value}"));
    }
    if let Some(value) = doc
        .field("updatedAt")
        .filter(|value| !value.trim().is_empty())
    {
        items.push(format!("updated {}", completed_at_compact(value)));
    }
    items
}

fn append_accord_lines(lines: &mut Vec<Line<'static>>, doc: &Document, theme: &TuiTheme) {
    let has_accord_detail = [
        "accord.claimedAt",
        "accord.deliveredAt",
        "accord.summary",
        "accord.evidence",
        "accord.validation",
        "accord.deliverables",
        "accord.filesChanged",
        "accord.note",
        "accord.reason",
    ]
    .iter()
    .any(|key| doc.field(key).is_some());

    if !has_accord_detail {
        return;
    }

    lines.push(Line::from(""));
    lines.push(section_heading("Accord detail", theme));
    push_compact_optional(lines, "claimed", doc.field("accord.claimedAt"), theme);
    push_compact_optional(lines, "delivered", doc.field("accord.deliveredAt"), theme);
    push_compact_optional(lines, "summary", doc.field("accord.summary"), theme);
    push_array_detail_lines(lines, "evidence", doc.field("accord.evidence"), theme);
    push_array_detail_lines(
        lines,
        "validation commands",
        doc.field("accord.validation"),
        theme,
    );
    push_array_detail_lines(
        lines,
        "deliverables",
        doc.field("accord.deliverables"),
        theme,
    );
    push_array_detail_lines(
        lines,
        "accord files",
        doc.field("accord.filesChanged"),
        theme,
    );
    push_compact_optional(lines, "note", doc.field("accord.note"), theme);
    push_compact_optional(lines, "reason", doc.field("accord.reason"), theme);
}

fn append_accord_counts(lines: &mut Vec<Line<'static>>, events: &[LogEvent], theme: &TuiTheme) {
    let counts = accord_counts(events);
    if counts.attempt_count == 0 && counts.rework_count == 0 && counts.discarded_count == 0 {
        return;
    }
    lines.push(Line::from(""));
    lines.push(section_heading("Accord history", theme));
    push_compact_optional(
        lines,
        "Attempts",
        Some(&counts.attempt_count.to_string()),
        theme,
    );
    push_compact_optional(
        lines,
        "Reworks",
        Some(&counts.rework_count.to_string()),
        theme,
    );
    push_compact_optional(
        lines,
        "Discarded",
        Some(&counts.discarded_count.to_string()),
        theme,
    );
}

fn push_array_detail_lines(
    lines: &mut Vec<Line<'static>>,
    label: &str,
    value: Option<&str>,
    theme: &TuiTheme,
) {
    let values = value.map(parse_field_values).unwrap_or_default();
    if values.is_empty() {
        return;
    }
    lines.push(Line::from(Span::styled(
        format!("{label}:"),
        theme.label_style(),
    )));
    for item in values {
        lines.push(Line::from(vec![
            Span::styled("  - ", theme.markdown_list_style()),
            Span::styled(item, theme.text_style()),
        ]));
    }
}

fn event_summary(summary: Option<&str>, data: Option<&serde_json::Value>) -> String {
    if let Some(summary) = summary {
        return summary.to_string();
    }
    let Some(data) = data else {
        return "-".to_string();
    };
    if let Some(title) = data.get("title").and_then(serde_json::Value::as_str) {
        return title.to_string();
    }
    if let Some(fields) = data.get("fields").and_then(serde_json::Value::as_array) {
        let fields = fields
            .iter()
            .filter_map(serde_json::Value::as_str)
            .collect::<Vec<_>>()
            .join(", ");
        if !fields.is_empty() {
            return format!("Updated: {fields}");
        }
    }
    if let Some((from, to)) = data
        .get("from")
        .and_then(serde_json::Value::as_str)
        .zip(data.get("to").and_then(serde_json::Value::as_str))
    {
        return format!("{from} → {to}");
    }
    if let Some((action, rule_id)) = data
        .get("action")
        .and_then(serde_json::Value::as_str)
        .zip(data.get("ruleId").and_then(serde_json::Value::as_str))
    {
        return format!("{action} {rule_id}");
    }
    if let Some((link_type, target)) = data
        .get("type")
        .and_then(serde_json::Value::as_str)
        .zip(data.get("target").and_then(serde_json::Value::as_str))
    {
        return format!("{link_type} {target}");
    }
    data.get("reason")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("-")
        .to_string()
}

fn append_event_lines(lines: &mut Vec<Line<'static>>, events: &[LogEvent], theme: &TuiTheme) {
    if events.is_empty() {
        return;
    }

    lines.push(Line::from(""));
    lines.push(section_heading("Event timeline", theme));
    for event in events.iter().rev().take(8).rev() {
        let ts = if event.ts.is_empty() {
            "unknown time".to_string()
        } else {
            event.ts.clone()
        };
        let summary = if event.summary.is_empty() {
            "-".to_string()
        } else {
            event.summary.clone()
        };
        lines.push(Line::from(vec![
            Span::styled(format!("{ts} "), theme.muted_style()),
            Span::styled(
                format!("{} ", event.event),
                theme.status_style(StatusTone::Accent),
            ),
            Span::styled(summary, theme.text_style()),
        ]));
    }
}

fn truncate_for_log(value: &str, max_chars: usize) -> String {
    let char_count = value.chars().count();
    if char_count <= max_chars {
        return value.to_string();
    }
    if max_chars == 0 {
        return String::new();
    }

    let mut output = value
        .chars()
        .take(max_chars.saturating_sub(1))
        .collect::<String>()
        .trim_end()
        .to_string();
    output.push('…');
    output
}
