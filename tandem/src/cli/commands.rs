//! Typed CLI-to-application conversion and dispatch.
use super::model::*;
use crate::project::sync::{self, Mode, Outcome, Report, Upgraded};
use crate::project::TandemProject;
use crate::{app, CliError};

/// Publishes a mutation that created a record, so its ID is final.
fn publish(project: &TandemProject) -> Report {
    sync::sync(project, Mode::Publish).unwrap_or_else(|error| Report::pending(error.message))
}

/// Reports a saved change. Nothing is committed, fetched or pushed here;
/// `tandem sync` is the one way to publish and receive board changes.
fn save(project: &TandemProject) -> Report {
    if project.git().is_none() {
        return Report::not_git();
    }
    Report::pending("run `tandem sync`".to_string())
}

fn open_read() -> Result<(TandemProject, Vec<String>), CliError> {
    let project = app::project::open()?;
    crate::project::cache_reads();
    let mut warnings: Vec<String> = app::project::historical(&project).into_iter().collect();
    warnings.extend(project.held_edit_warnings());
    Ok((project, warnings))
}

fn sync_json(report: &Report) -> serde_json::Value {
    let (status, message) = match &report.outcome {
        Outcome::Synced => ("synced", None),
        Outcome::Pending(reason) => ("pending", Some(reason.clone())),
        Outcome::LocalOnly => ("local-only", None),
        Outcome::NotGit => ("not-git", None),
    };
    let renamed: serde_json::Map<String, serde_json::Value> = report
        .renames
        .iter()
        .map(|(old, new)| (old.clone(), serde_json::Value::String(new.clone())))
        .collect();
    serde_json::json!({
        "status": status,
        "message": message,
        "renamed": renamed,
        "conflicts": report.conflicts.iter().map(|c| serde_json::json!({"id": c.id, "reason": c.reason})).collect::<Vec<_>>(),
        "held": report.held.iter().map(|h| serde_json::json!({"path": h.path, "reason": h.reason, "id": h.id})).collect::<Vec<_>>(),
    })
}

fn sync_text(report: &Report) -> String {
    let mut text = match &report.outcome {
        Outcome::Synced => "synced".to_string(),
        Outcome::Pending(reason) => format!("saved locally; pending sync ({reason})"),
        Outcome::LocalOnly => "saved locally (no Git remote to sync with)".to_string(),
        Outcome::NotGit => "saved (board is not in a Git repository)".to_string(),
    };
    for (old, new) in &report.renames {
        text.push_str(&format!("\n  {old} is now {new}"));
    }
    for conflict in &report.conflicts {
        text.push_str(&format!(
            "\n  conflict: {}: {}",
            conflict.id, conflict.reason
        ));
    }
    for held in &report.held {
        text.push_str(&format!("\n  held: {}: {}", held.path, held.reason));
    }
    text
}

fn print_warnings(warnings: &[String]) {
    for warning in warnings {
        eprintln!("Warning: {warning}");
    }
}

/// Opens the board for a change to `id`, mapping an outdated provisional ID
/// and refusing a record with an unresolved sync conflict.
fn open_write_for(id: &str) -> Result<(TandemProject, String), CliError> {
    let project = app::project::open_for_write()?;
    let id = project.current_id(id)?;
    refuse_conflicted(&project, &id)?;
    project.refuse_held(&id)?;
    Ok((project, id))
}

fn refuse_conflicted(project: &TandemProject, id: &str) -> Result<(), CliError> {
    if let Some(conflict) = sync::conflict_for(project, id) {
        return Err(CliError::user(format!(
            "{id} has an unresolved sync conflict ({}). Resolve it with `tandem sync resolve {id} --keep local|remote|edited`.",
            conflict.reason
        )));
    }
    Ok(())
}

fn map_ids(project: &TandemProject, ids: Vec<String>) -> Result<Vec<String>, CliError> {
    ids.into_iter().map(|id| project.current_id(&id)).collect()
}

pub(crate) fn dispatch(command: Command, json: bool) -> Result<super::StartupRequest, CliError> {
    match command {
        Command::Init(args) => {
            let outcome = app::project::initialize(app::project::InitOptions {
                title: args.title,
                force: false,
            })?;
            let report = publish(&outcome.project);
            let rules: Vec<_> = outcome.rules.iter().map(|rule| serde_json::json!({
                "id":report.renamed(&rule.rule_id), "category":rule.category, "rule":rule.rule, "enabled":true,
            })).collect();
            if json {
                println!(
                    "{}",
                    serde_json::json!({"ok":true,"data":{
                    "title":outcome.title,"root":outcome.project.root().display().to_string(),
                    "rules":rules,"pointers":outcome.pointers,"sync":sync_json(&report)
                },"warnings":[]})
                );
            } else {
                println!("Initialized {} ({})", outcome.title, sync_text(&report));
                for rule in &outcome.rules {
                    println!("{}\tOn\t{}", report.renamed(&rule.rule_id), rule.rule);
                }
                for pointer in &outcome.pointers {
                    println!("{}: {}", pointer.file, pointer.status);
                }
            }
            Ok(super::StartupRequest::Exit)
        }
        Command::Add(args) => add(args, json),
        Command::Show(args) => show(args, json),
        Command::Assignment(args) => assignment(args, json),
        Command::List(args) => list(args, json),
        Command::Search(args) => search(args, json),
        Command::Update(args) => update(args, json),
        Command::Accord(args) => accord(args, json),
        Command::Review(args) => review(args, json),
        Command::Answer(args) => answer(args, json),
        Command::Complete(args) => complete(args, json),
        Command::Cancel(args) => cancel(args, json),
        Command::Link(args) => link(args, json),
        Command::Sync(args) => sync_command(args, json),
        Command::Migrate(args) => migrate(args, json),
        Command::Rules(args) => rules(args, json),
        Command::Tui(args) => Ok(super::StartupRequest::Tui(args.add_workspaces)),
    }
}

fn add_task_response_id(
    project: &TandemProject,
    report: &Report,
    provisional_id: &str,
    warnings: &mut Vec<String>,
) -> String {
    let id = report.renamed(provisional_id);
    if !matches!(&report.outcome, Outcome::Synced) {
        return id;
    }

    match project.current_id(&id) {
        Ok(current_id) => {
            if crate::protocol::ids::is_provisional(&current_id) {
                warnings.push(format!(
                    "task was saved and synced, but its final ID could not be resolved; retaining provisional ID {current_id}"
                ));
            }
            current_id
        }
        Err(error) => {
            warnings.push(format!(
                "task was saved and synced, but final-ID resolution failed: {}; retaining known ID {id}",
                error.message
            ));
            id
        }
    }
}

fn add(args: AddArgs, json: bool) -> Result<super::StartupRequest, CliError> {
    let project = app::project::open_for_write()?;
    match args.command {
        AddCommand::Task(task) => {
            let outcome = app::tasks::add(
                &project,
                app::tasks::AddOptions {
                    title: Some(task.title),
                    acceptance: task.acceptance,
                    description: task.body,
                    assignee: task.claim,
                    kind: task.kind,
                    priority: task.priority,
                    effort: task.effort,
                    tags: task.tag,
                    due_date: task.due_date,
                    parent: task
                        .parent
                        .map(|parent| project.current_id(&parent))
                        .transpose()?,
                    blockers: map_ids(&project, task.blocker)?,
                    references: task.reference,
                    related_files: task.related_file,
                    constraints: task.constraint,
                    validations: task.validation,
                    ..Default::default()
                },
            )?;
            let report = publish(&project);
            let mut warnings = outcome.warnings;
            let id = add_task_response_id(&project, &report, &outcome.id, &mut warnings);
            if json {
                println!(
                    "{}",
                    serde_json::json!({"ok":true,"data":{"id":id,"sync":sync_json(&report)},"warnings":warnings})
                );
            } else {
                print_warnings(&warnings);
                println!(
                    "Created task\nID: {id}\nTitle: {}\nSync: {}",
                    outcome.title,
                    sync_text(&report)
                );
            }
        }
        AddCommand::Decision(decision) => {
            let outcome = app::decisions::add(
                &project,
                app::decisions::AddOptions {
                    title: Some(decision.title),
                    body: decision.body,
                    deciders: decision.decider,
                    supersedes: decision.supersedes,
                    references: decision.reference,
                    tags: decision.tag,
                    ..Default::default()
                },
            )?;
            let report = publish(&project);
            let id = report.renamed(&outcome.id);
            if json {
                println!(
                    "{}",
                    serde_json::json!({"ok":true,"data":{"id":id,"sync":sync_json(&report)},"warnings":outcome.warnings})
                );
            } else {
                println!(
                    "Created decision\nID: {id}\nTitle: {}\nSync: {}",
                    outcome.title,
                    sync_text(&report)
                );
            }
        }
    }
    Ok(super::StartupRequest::Exit)
}

fn assignment(args: IdArgs, json: bool) -> Result<super::StartupRequest, CliError> {
    let (project, mut warnings) = open_read()?;
    let id = project.current_id(&args.id)?;
    let outcome = app::assignment::read(&project, &id)?;
    warnings.extend(outcome.warnings.iter().cloned());
    if json {
        println!(
            "{}",
            serde_json::json!({"ok":true,"data":outcome.data,"warnings":warnings})
        );
    } else {
        for warning in &warnings {
            eprintln!("Warning: {warning}");
        }
        println!(
            "Assignment {}\nDefinition token: {}\nDependencies clear: {}\nMilestones: {}",
            outcome.data.root.id,
            outcome.data.definition_token,
            outcome.data.dependency_readiness.all_clear,
            outcome.data.milestones.len()
        );
        for issue in outcome.data.dependency_readiness.issues {
            println!(
                "Blocked by {} ({}): {}",
                issue.id, issue.status, issue.reason
            );
        }
    }
    Ok(super::StartupRequest::Exit)
}

/// Rejects a `--kind` filter value outside the Task kind vocabulary.
fn validate_kind_filter(kind: Option<&str>) -> Result<(), CliError> {
    match kind {
        Some(kind) => crate::protocol::document::validate_task_kind(kind)
            .map_err(|message| CliError::user(format!("Validation failed: {message}"))),
        None => Ok(()),
    }
}

fn list(args: ListArgs, json: bool) -> Result<super::StartupRequest, CliError> {
    if args.no_sync {
        // Reads never sync; the flag stays accepted so existing callers keep working.
        print_warnings(&[
            "reads never sync, so --no-sync has no effect; it can be removed".to_string(),
        ]);
    }
    let (project, warnings) = open_read()?;
    let docs = app::queries::documents_for_scope(
        &project,
        match args.scope {
            Scope::Active => app::queries::Scope::Active,
            Scope::Archived => app::queries::Scope::Archived,
            Scope::All => app::queries::Scope::All,
        },
    )?;
    validate_kind_filter(args.kind.as_deref())?;
    let filter = app::queries::ListFilter {
        state: args.state.as_deref(),
        kind: args.kind.as_deref(),
        doc_type: args.r#type.as_deref(),
        priority: args.priority.as_deref(),
        effort: args.effort.as_deref(),
        tags: &args.tag,
        assignee: args.assignee.as_deref(),
        parent: args.parent.as_deref(),
        accord: args.accord.as_deref(),
        decision_status: args.decision_status.as_deref(),
        resolution: args.resolution.as_deref(),
    };
    let mut documents = app::queries::filter_documents(docs, &filter);
    if args.link.is_some() || args.linked_to.is_some() {
        let linked_to = args
            .linked_to
            .as_deref()
            .map(|id| project.current_id(id))
            .transpose()?;
        documents = app::links::filter_documents(
            documents,
            &project.read_documents()?,
            args.link.as_deref(),
            linked_to.as_deref(),
        )?;
    }
    if let Some(limit) = args.limit {
        documents.truncate(limit);
    }
    if json {
        println!(
            "{}",
            serde_json::json!({"ok":true,"data":documents.iter().map(app::dto::list_item).collect::<Vec<_>>(),"warnings":warnings})
        );
    } else {
        print_warnings(&warnings);
        for doc in documents {
            println!("{}\t{}", doc.id(), doc.title());
        }
    }
    Ok(super::StartupRequest::Exit)
}

fn show(args: ShowArgs, json: bool) -> Result<super::StartupRequest, CliError> {
    let (project, sync_warnings) = open_read()?;
    if let Some(doc) = project.find_document(&args.id)? {
        if json {
            let read = app::queries::load_read(&project)?;
            let detail = if args.children {
                app::dto::detail_with_children(&read, &doc)?
            } else {
                app::dto::detail(&read, &doc)?
            };
            let mut warnings = sync_warnings;
            warnings.extend(read.warnings.iter().cloned());
            println!(
                "{}",
                serde_json::json!({"ok":true,"data":detail,"warnings":warnings})
            );
        } else {
            let mut warnings = sync_warnings;
            let children = args
                .children
                .then(|| {
                    let read = app::queries::load_read(&project)?;
                    let rows = app::dto::children_with_log(&read, &doc)?;
                    warnings.extend(read.warnings.iter().cloned());
                    Ok::<_, CliError>(rows)
                })
                .transpose()?;
            print_warnings(&warnings);
            let documents = project
                .read_documents()?
                .into_iter()
                .map(|document| (document.id().to_string(), document))
                .collect();
            let (outgoing, incoming) = app::links::dtos(&documents, doc.id());
            print!(
                "{}",
                show_text(
                    &doc,
                    app::links::text_lines(&outgoing, &incoming),
                    children.as_deref()
                )
            );
        }
        return Ok(super::StartupRequest::Exit);
    }
    if let Some(rule) = app::queries::find_rule(&project, &args.id)? {
        if args.children {
            return Err(CliError::usage(format!(
                "--children not valid for rules: {}",
                rule.id
            )));
        }
        if json {
            println!(
                "{}",
                serde_json::json!({"ok":true,"data":{"id":rule.id,"category":rule.category,"text":rule.text},"warnings":[]})
            );
        } else {
            println!(
                "ID: {}\nCategory: {}\nRule: {}",
                rule.id, rule.category, rule.text
            );
        }
        return Ok(super::StartupRequest::Exit);
    }
    Err(CliError::user(format!("document not found: {}", args.id)))
}

/// Renders the short human identity-and-status block for `show`.
///
/// This is deliberately not a terminal rendering of the whole record. The TUI
/// is the human read surface; `--json` is the machine read surface.
fn show_text(
    doc: &crate::project::StoredDocument,
    link_lines: Vec<String>,
    children: Option<&[app::dto::ChildRowDto]>,
) -> String {
    let mut lines = vec![
        format!("ID: {}", doc.id()),
        format!("Type: {}", doc.doc_type()),
        format!("Title: {}", doc.title()),
        format!("Location: {}", doc.location.as_str()),
    ];
    if let Some(state) = doc.field("state") {
        lines.push(format!("State: {state}"));
    }
    if let Some(status) = crate::protocol::accord::status(doc) {
        lines.push(format!("Accord: {status}"));
    }
    if let Some(assignee) = doc.field("assignee") {
        lines.push(format!("Assignee: {assignee}"));
    }
    lines.extend(link_lines);
    if let Some(children) = children {
        lines.push(format!("Children: {}", children.len()));
        lines.extend(children.iter().map(child_text));
    }
    lines.push(String::new());
    lines.join("\n")
}

/// One tab-separated child row: id, state, accord, last log line, title.
fn child_text(child: &app::dto::ChildRowDto) -> String {
    let accord = child.summary.accord_status.as_deref().unwrap_or("-");
    let last_log = child
        .last_log
        .as_ref()
        .map(last_log_text)
        .unwrap_or_else(|| "-".to_string());
    format!(
        "{}\t{}\t{}\t{}\t{}",
        child.summary.id, child.display_state, accord, last_log, child.summary.title
    )
}

fn last_log_text(log: &app::dto::LastLogDto) -> String {
    match &log.summary {
        Some(summary) => format!("{} {} {}", log.ts, log.event, summary),
        None => format!("{} {}", log.ts, log.event),
    }
}

fn search(args: SearchArgs, json: bool) -> Result<super::StartupRequest, CliError> {
    let (project, warnings) = open_read()?;
    let docs = app::queries::documents_for_scope(
        &project,
        match args.scope {
            Scope::Active => app::queries::Scope::Active,
            Scope::Archived => app::queries::Scope::Archived,
            Scope::All => app::queries::Scope::All,
        },
    )?;
    validate_kind_filter(args.kind.as_deref())?;
    let filter = app::queries::SearchFilter {
        query: &args.query,
        state: args.state.as_deref(),
        kind: args.kind.as_deref(),
        doc_type: args.r#type.as_deref(),
        tags: &args.tag,
        parent: args.parent.as_deref(),
    };
    let mut results = app::queries::search_documents(docs, &filter);
    if let Some(limit) = args.limit {
        results.truncate(limit);
    }
    if json {
        println!(
            "{}",
            serde_json::json!({"ok":true,"data":results.iter().map(|r| serde_json::json!({"id":r.doc.id(),"title":r.doc.title(),"snippet":r.snippet})).collect::<Vec<_>>(),"warnings":warnings})
        );
    } else {
        print_warnings(&warnings);
        for result in results {
            println!(
                "{}\t{}\t{}",
                result.doc.id(),
                result.doc.title(),
                result.snippet
            );
        }
    }
    Ok(super::StartupRequest::Exit)
}

fn update(mut args: UpdateArgs, json: bool) -> Result<super::StartupRequest, CliError> {
    let (project, id) = open_write_for(&args.id)?;
    args.id = id;
    args.parent = args
        .parent
        .map(|parent| project.current_id(&parent))
        .transpose()?;
    args.blocker = map_ids(&project, args.blocker)?;
    let resolved_type = project
        .find_document(&args.id)?
        .map(|doc| doc.doc_type().to_string());
    match resolved_type.as_deref() {
        Some("task") => {
            reject_decision_only_flags(&args)?;
            let outcome = app::tasks::update(
                &project,
                app::tasks::UpdateOptions {
                    id: args.id,
                    title: args.title,
                    body: args.body,
                    kind: args.kind,
                    priority: args.priority,
                    effort: args.effort,
                    due_date: args.due_date,
                    parent: args.parent,
                    tags: args.tag,
                    blockers: args.blocker,
                    references: args.reference,
                    related_files: args.related_file,
                    acceptance: args.acceptance,
                    constraints: args.constraint,
                    validations: args.validation,
                    clear: args.clear,
                    ..Default::default()
                },
            )?;
            let report = save(&project);
            print_update_outcome(
                json,
                &report.renamed(&outcome.id),
                &outcome.changes,
                &outcome.warnings,
                &report,
            );
        }
        Some("decision") => {
            reject_task_only_flags(&args)?;
            let outcome = app::decisions::update(
                &project,
                app::decisions::UpdateOptions {
                    id: args.id,
                    title: args.title,
                    body: args.body,
                    status: args.status,
                    deciders: args.decider,
                    supersedes: args.supersedes,
                    references: args.reference,
                    related_files: args.related_file,
                    tags: args.tag,
                    clear: args.clear,
                },
            )?;
            let report = save(&project);
            print_update_outcome(
                json,
                &report.renamed(&outcome.id),
                &outcome.changes,
                &outcome.warnings,
                &report,
            );
        }
        Some(other) => {
            return Err(CliError::user(format!(
                "update does not support document type `{other}` in v0: {}",
                args.id
            )));
        }
        None => return Err(CliError::user(format!("document not found: {}", args.id))),
    }
    Ok(super::StartupRequest::Exit)
}

/// Rejects Decision-only flags on a resolved Task before any application write.
fn reject_decision_only_flags(args: &UpdateArgs) -> Result<(), CliError> {
    let mut invalid = Vec::new();
    if args.status.is_some() {
        invalid.push("--status");
    }
    if !args.decider.is_empty() {
        invalid.push("--decider");
    }
    if !args.supersedes.is_empty() {
        invalid.push("--supersedes");
    }
    reject_update_flags("task", &invalid)
}

/// Rejects Task-only flags on a resolved Decision before any application write.
fn reject_task_only_flags(args: &UpdateArgs) -> Result<(), CliError> {
    let mut invalid = Vec::new();
    if args.kind.is_some() {
        invalid.push("--kind");
    }
    if args.priority.is_some() {
        invalid.push("--priority");
    }
    if args.effort.is_some() {
        invalid.push("--effort");
    }
    if args.due_date.is_some() {
        invalid.push("--due-date");
    }
    if args.parent.is_some() {
        invalid.push("--parent");
    }
    if !args.blocker.is_empty() {
        invalid.push("--blocker");
    }
    if !args.acceptance.is_empty() {
        invalid.push("--acceptance");
    }
    if !args.constraint.is_empty() {
        invalid.push("--constraint");
    }
    if !args.validation.is_empty() {
        invalid.push("--validation");
    }
    reject_update_flags("decision", &invalid)
}

fn reject_update_flags(document_type: &str, flags: &[&str]) -> Result<(), CliError> {
    if flags.is_empty() {
        Ok(())
    } else {
        Err(CliError::usage(format!(
            "update flags not valid for {document_type} documents: {}",
            flags.join(", ")
        )))
    }
}

/// Shared success output for the type-aware update command.
///
/// Warnings are returned in the JSON envelope and written to stderr in human
/// mode so they are never silently dropped.
fn print_update_outcome(
    json: bool,
    id: &str,
    changes: &[app::tasks::UpdateChange],
    warnings: &[String],
    report: &Report,
) {
    if json {
        println!(
            "{}",
            serde_json::json!({"ok":true,"data":{"id":id,"changes":changes.iter().map(|c| &c.field).collect::<Vec<_>>(),"sync":sync_json(report)},"warnings":warnings})
        );
    } else {
        for warning in warnings {
            eprintln!("Warning: {warning}");
        }
        if changes.is_empty() {
            println!("No changes for {id}");
        } else {
            println!(
                "Updated {}: {}",
                id,
                changes
                    .iter()
                    .map(|change| change.field.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            );
        }
        println!("Sync: {}", sync_text(report));
    }
}

fn accord(args: AccordArgs, json: bool) -> Result<super::StartupRequest, CliError> {
    let (action, id, options) = match args.command {
        AccordCommand::Claim(v) => (
            "claim",
            v.id,
            app::accord::AccordOptions {
                assignee: Some(v.assignee),
                ..Default::default()
            },
        ),
        AccordCommand::Deliver(v) => (
            "deliver",
            v.id,
            app::accord::AccordOptions {
                summary: Some(v.summary),
                evidence: v.evidence,
                files_changed: v.file_changed,
                ..Default::default()
            },
        ),
        AccordCommand::Rework(v) => (
            "rework",
            v.id,
            app::accord::AccordOptions {
                note: Some(v.note),
                ..Default::default()
            },
        ),
        AccordCommand::Block(v) => (
            "block",
            v.id,
            app::accord::AccordOptions {
                note: Some(v.note),
                ..Default::default()
            },
        ),
        AccordCommand::Resume(v) => ("resume", v.id, Default::default()),
        AccordCommand::Release(v) => (
            "release",
            v.id,
            app::accord::AccordOptions {
                note: Some(v.note),
                disposition: v.disposition,
                ..Default::default()
            },
        ),
        AccordCommand::Fail(v) => (
            "fail",
            v.id,
            app::accord::AccordOptions {
                note: Some(v.note),
                ..Default::default()
            },
        ),
    };
    let (project, id) = open_write_for(&id)?;
    let outcome = app::accord::transition(
        &project,
        action,
        app::accord::AccordOptions { id, ..options },
    )?;
    let report = save(&project);
    let id = report.renamed(&outcome.id);
    if json {
        println!(
            "{}",
            serde_json::json!({"ok":true,"data":{"id":id,"status":outcome.status,"event":outcome.event_name,"recordWritten":true,"sync":sync_json(&report)},"warnings":[]})
        );
    } else {
        println!(
            "Accord {id}: {} (record written; {})",
            outcome.status,
            sync_text(&report)
        );
    }
    Ok(super::StartupRequest::Exit)
}

fn review(args: ReviewArgs, json: bool) -> Result<super::StartupRequest, CliError> {
    let (project, id) = open_write_for(&args.id)?;
    let outcome = app::review::transition(
        &project,
        "request",
        app::review::ReviewOptions {
            id,
            criterion: args.criterion,
            note: Some(args.note),
            reviewer: args.reviewer,
            kind: args.kind,
        },
    )?;
    let report = save(&project);
    let id = report.renamed(&outcome.id);
    if json {
        println!(
            "{}",
            serde_json::json!({"ok":true,"data":{"id":id,"state":outcome.state,"recordWritten":true,"sync":sync_json(&report)},"warnings":[]})
        );
    } else {
        println!(
            "Validation requested for {id} (record written; {})",
            sync_text(&report)
        );
    }
    Ok(super::StartupRequest::Exit)
}

fn answer(args: AnswerArgs, json: bool) -> Result<super::StartupRequest, CliError> {
    let (project, id) = open_write_for(&args.id)?;
    let outcome = app::review::answer(
        &project,
        &id,
        &args.question,
        &args.action,
        &args.note,
        "cli",
    )?;
    let report = save(&project);
    let final_id = report.renamed(&outcome.row.id);
    let mut row = outcome.row;
    row.id = final_id.clone();
    if json {
        println!(
            "{}",
            serde_json::json!({"ok":true,"data":row,"warnings":outcome.warnings})
        );
    } else {
        print_warnings(&outcome.warnings);
        println!(
            "Answered {} ({}, {}; {})",
            final_id,
            outcome.action,
            outcome.state,
            sync_text(&report)
        );
    }
    Ok(super::StartupRequest::Exit)
}

fn complete(args: CompleteArgs, json: bool) -> Result<super::StartupRequest, CliError> {
    let delivery =
        app::tasks::CompleteDelivery::from_flags(args.summary, args.evidence, args.file_changed)?;
    let (project, id) = open_write_for(&args.id)?;
    let fixed_by = args
        .fixed_by
        .map(|target| project.current_id(&target))
        .transpose()?;
    let outcome = app::tasks::complete(
        &project,
        app::tasks::CompleteOptions {
            id,
            reviewer: args.reviewer,
            note: args.note,
            review_answer: None,
            fixed_by,
            delivery,
        },
    )?;
    let report = save(&project);
    let id = report.renamed(&outcome.id);
    if json {
        println!(
            "{}",
            serde_json::json!({"ok":true,"data":{"id":id,"recordWritten":true,"sync":sync_json(&report)},"warnings":outcome.warnings})
        );
    } else {
        for warning in &outcome.warnings {
            eprintln!("Warning: {warning}");
        }
        println!("Completed {id} (record written; {})", sync_text(&report));
    }
    Ok(super::StartupRequest::Exit)
}

fn link(args: LinkArgs, json: bool) -> Result<super::StartupRequest, CliError> {
    let (adding, edit) = match args.command {
        LinkCommand::Add(edit) => (true, edit),
        LinkCommand::Remove(edit) => (false, edit),
    };
    let (project, id) = open_write_for(&edit.id)?;
    let target = project.current_id(&edit.target)?;
    let outcome = if adding {
        app::links::add(&project, &id, &edit.link_type, &target)?
    } else {
        app::links::remove(&project, &id, &edit.link_type, &target)?
    };
    let report = save(&project);
    let id = report.renamed(&outcome.id);
    let target = report.renamed(&outcome.target);
    if json {
        println!(
            "{}",
            serde_json::json!({"ok":true,"data":{"id":id,"type":outcome.link_type,"target":target,"changed":outcome.changed,"recordWritten":outcome.changed,"sync":sync_json(&report)},"warnings":[]})
        );
    } else if !outcome.changed {
        println!("Unchanged: {id} already {} {target}", outcome.link_type);
    } else {
        println!(
            "{} {id} {} {target} (record written; {})",
            if adding { "Linked" } else { "Unlinked" },
            outcome.link_type,
            sync_text(&report)
        );
    }
    Ok(super::StartupRequest::Exit)
}

fn cancel(args: CancelArgs, json: bool) -> Result<super::StartupRequest, CliError> {
    let (project, id) = open_write_for(&args.id)?;
    let outcome = app::tasks::cancel(&project, &id, &args.note, args.reviewer)?;
    let report = save(&project);
    let id = report.renamed(&outcome.id);
    if json {
        println!(
            "{}",
            serde_json::json!({"ok":true,"data":{"id":id,"recordWritten":true,"sync":sync_json(&report)},"warnings":[]})
        );
    } else {
        println!("Canceled {id} (record written; {})", sync_text(&report));
    }
    Ok(super::StartupRequest::Exit)
}

fn rules(args: RulesArgs, json: bool) -> Result<super::StartupRequest, CliError> {
    if let RulesCommand::List { category, all } = args.command {
        let (project, mut warnings) = open_read()?;
        let values = app::rules::list(&project, category.as_deref(), all)?;
        warnings.extend(app::project::warnings(&project)?);
        if json {
            println!(
                "{}",
                serde_json::json!({"ok":true,"data":values.iter().map(|r| serde_json::json!({"id":r.id,"category":r.category,"rule":r.text,"source":r.source,"enabled":r.enabled})).collect::<Vec<_>>(),"warnings":warnings})
            );
        } else {
            print_warnings(&warnings);
            for r in values {
                println!(
                    "{}\t{}\t{}",
                    r.id,
                    if r.enabled { "On" } else { "Off" },
                    r.text
                );
            }
        }
        return Ok(super::StartupRequest::Exit);
    }
    if let RulesCommand::Enable { ref id } | RulesCommand::Disable { ref id } = args.command {
        let enabled = matches!(args.command, RulesCommand::Enable { .. });
        let project = app::project::open_for_write()?;
        let outcome = app::rules::set_enabled(&project, id, enabled)?;
        let report = save(&project);
        let id = report.renamed(&outcome.rule_id);
        if json {
            println!(
                "{}",
                serde_json::json!({"ok":true,"data":{
                "id":id,"enabled":outcome.enabled,"changed":outcome.changed,"sync":sync_json(&report)
            },"warnings":[]})
            );
        } else {
            println!(
                "{} {id}: {} ({})",
                if outcome.changed {
                    "Changed"
                } else {
                    "Unchanged"
                },
                if outcome.enabled { "On" } else { "Off" },
                sync_text(&report)
            );
        }
        return Ok(super::StartupRequest::Exit);
    }
    let (project, rule_id, verb, resolve_added_id) = match args.command {
        RulesCommand::List { .. } | RulesCommand::Enable { .. } | RulesCommand::Disable { .. } => {
            unreachable!("handled above")
        }
        RulesCommand::Add {
            category,
            text,
            source,
        } => {
            let project = app::project::open_for_write()?;
            let o = app::rules::add(&project, &category, &text, source)?;
            (project, o.rule_id, "Created", true)
        }
        RulesCommand::Edit {
            id,
            text,
            source,
            clear,
        } => {
            let (project, id) = open_write_for(&id)?;
            let id = app::rules::current_rule_id(&project, &id)?;
            let clear_source = clear.iter().any(|field| field == "source");
            let o = app::rules::edit(&project, &id, &text, source, clear_source)?;
            (project, o.rule_id, "Updated", false)
        }
        RulesCommand::Delete { id } => {
            let (project, id) = open_write_for(&id)?;
            let id = app::rules::current_rule_id(&project, &id)?;
            let o = app::rules::delete(&project, &id)?;
            (project, o.rule_id, "Deleted", false)
        }
    };
    let report = if resolve_added_id {
        publish(&project)
    } else {
        save(&project)
    };
    let mut warnings = Vec::new();
    let provisional_or_renamed_id = report.renamed(&rule_id);
    let rule_id = if resolve_added_id && matches!(&report.outcome, Outcome::Synced) {
        match app::rules::current_rule_id(&project, &provisional_or_renamed_id) {
            Ok(id) => {
                if crate::protocol::ids::is_provisional(&id) {
                    warnings.push(format!(
                        "rule was saved and synced, but its final ID could not be resolved; retaining provisional ID {id}"
                    ));
                }
                id
            }
            Err(error) => {
                warnings.push(format!(
                    "rule was saved and synced, but final-ID resolution failed: {}; retaining known ID {provisional_or_renamed_id}",
                    error.message
                ));
                provisional_or_renamed_id
            }
        }
    } else {
        provisional_or_renamed_id
    };
    if json {
        println!(
            "{}",
            serde_json::json!({"ok":true,"data":{"id":rule_id,"sync":sync_json(&report)},"warnings":warnings})
        );
    } else {
        print_warnings(&warnings);
        println!("{verb} rule {rule_id} ({})", sync_text(&report));
    }
    Ok(super::StartupRequest::Exit)
}

fn sync_command(args: SyncArgs, json: bool) -> Result<super::StartupRequest, CliError> {
    let project = app::project::open()?;
    if let Some(message) = app::project::historical(&project) {
        return Err(CliError::user(message));
    }
    match args.command {
        None => {
            let report = sync::sync(&project, Mode::Refresh)?;
            if json {
                println!(
                    "{}",
                    serde_json::json!({"ok":true,"data":{"sync":sync_json(&report)},"warnings":[]})
                );
            } else {
                println!("Sync: {}", sync_text(&report));
            }
        }
        Some(SyncCommand::Status) => {
            let status = sync::status(&project)?;
            let last_fetch = status.last_fetch.map(crate::app::support::format_timestamp);
            if json {
                println!(
                    "{}",
                    serde_json::json!({"ok":true,"data":{
                        "git": status.git,
                        "remote": status.remote,
                        "published": status.published,
                        "pending": status.pending,
                        "lastFetch": last_fetch,
                        "lastError": status.last_error,
                        "conflicts": status.conflicts.iter().map(|c| serde_json::json!({"id": c.id, "reason": c.reason})).collect::<Vec<_>>(),
                        "held": status.held.iter().map(|h| serde_json::json!({"path": h.path, "reason": h.reason, "id": h.id})).collect::<Vec<_>>(),
                    },"warnings":[]})
                );
            } else if !status.git {
                println!("The board is not in a Git repository; it does not sync.");
            } else {
                match &status.remote {
                    Some(remote) => println!("Remote: {remote} (branch {})", sync::BRANCH),
                    None => println!("Remote: none (local-only board)"),
                }
                println!(
                    "Local changes: {}",
                    if status.pending {
                        "waiting to sync"
                    } else {
                        "none"
                    }
                );
                println!("Last fetch: {}", last_fetch.as_deref().unwrap_or("never"));
                if let Some(error) = &status.last_error {
                    println!("Last problem: {error}");
                }
                if status.conflicts.is_empty() && status.held.is_empty() {
                    println!("Conflicts: none");
                }
                for conflict in &status.conflicts {
                    println!(
                        "Conflict: {}: {}\n  resolve: tandem sync resolve {} --keep local|remote|edited",
                        conflict.id, conflict.reason, conflict.id
                    );
                }
                for held in &status.held {
                    println!("Held edit: {}: {}", held.path, held.reason);
                    if let Some(id) = &held.id {
                        println!("  resolve: tandem sync resolve {id} --keep remote");
                    }
                }
            }
        }
        Some(SyncCommand::Resolve(resolve)) => {
            let id = project.current_id(&resolve.id)?;
            let keep = match resolve.keep {
                KeepChoice::Local => sync::Keep::Local,
                KeepChoice::Remote => sync::Keep::Remote,
                KeepChoice::Edited => sync::Keep::Edited,
            };
            sync::resolve(&project, &id, keep)?;
            let report = sync::sync(&project, Mode::Refresh)
                .unwrap_or_else(|error| Report::pending(error.message));
            if json {
                println!(
                    "{}",
                    serde_json::json!({"ok":true,"data":{"id":report.renamed(&id),"sync":sync_json(&report)},"warnings":[]})
                );
            } else {
                println!("Resolved {id} ({})", sync_text(&report));
            }
        }
    }
    Ok(super::StartupRequest::Exit)
}

fn migrate(args: MigrateArgs, json: bool) -> Result<super::StartupRequest, CliError> {
    let cwd = std::env::current_dir()?;
    if args.adopt {
        let report = crate::project::migrate::adopt(&cwd, args.dry_run)?;
        if json {
            println!(
                "{}",
                serde_json::json!({"ok":true,"data":{
                    "dryRun": report.dry_run,
                    "remote": report.remote,
                    "newRecords": report.new_records,
                    "changedRecords": report.changed_records,
                    "renumbered": report.renumbered.iter().map(|(old, new)| serde_json::json!({"old": old, "new": new})).collect::<Vec<_>>(),
                    "unpushedCommits": report.unpushed_commits,
                    "needsPull": report.needs_pull,
                    "kindsSkipped": report.kinds_skipped.iter().map(|(id, reason)| serde_json::json!({"id": id, "reason": reason})).collect::<Vec<_>>(),
                    "sync": report.sync.as_ref().map(sync_json),
                },"warnings":[]})
            );
        } else {
            let prefix = if report.dry_run {
                "Would adopt"
            } else {
                "Adopted"
            };
            println!(
                "{prefix} {} new and {} changed record(s) from this machine into the shared board on {}.",
                report.new_records.len(),
                report.changed_records.len(),
                report.remote
            );
            for (old, new) in &report.renumbered {
                println!("  {old} is now {new}");
            }
            if let Some(sync_report) = &report.sync {
                println!("Sync: {}", sync_text(sync_report));
            }
            if !report.unpushed_commits.is_empty() {
                println!(
                    "These unpushed commits also changed .tandem/. Their board changes are adopted; when `git pull` reports conflicts in .tandem/, resolve them with `git rm -r --cached .tandem` and continue:"
                );
                for commit in &report.unpushed_commits {
                    println!("  {commit}");
                }
            }
            if !report.kinds_skipped.is_empty() {
                println!("Tags left as tags (not converted to kinds):");
                for (id, reason) in &report.kinds_skipped {
                    println!("  {id}: {reason}");
                }
            }
            if report.needs_pull {
                println!("Next: run `git pull`. The board returns automatically afterwards.");
            }
        }
    } else {
        let report = crate::project::migrate::migrate(&cwd, args.dry_run)?;
        let to_version = crate::protocol::config::PROTOCOL_VERSION;
        if json {
            println!(
                "{}",
                serde_json::json!({"ok":true,"data":{
                    "dryRun": report.dry_run,
                    "fromVersion": report.from_version,
                    "toVersion": to_version,
                    "remote": report.remote,
                    "records": report.records,
                    "files": report.files,
                    "migratedFrom": report.migrated_from,
                    "sourceCommit": report.source_commit,
                    "upgraded": report.upgraded.map(|upgraded| match upgraded {
                        Upgraded::Published => "published",
                        Upgraded::Received => "received",
                        Upgraded::NotSynced => "notSynced",
                    }),
                    "kinds": {
                        "converted": report.kinds.converted.iter().map(|(id, kind)| serde_json::json!({"id": id, "kind": kind})).collect::<Vec<_>>(),
                        "skipped": report.kinds.skipped.iter().map(|(id, reason)| serde_json::json!({"id": id, "reason": reason})).collect::<Vec<_>>(),
                    },
                },"warnings":[]})
            );
        } else {
            let remote = report.remote.as_deref().unwrap_or("-");
            if report.from_version == "0.3.0" {
                if report.dry_run {
                    println!(
                        "Would move {} file(s) ({} record(s)) to the `tandem` branch on {remote} as protocol {to_version}, then create one source commit that stops tracking .tandem/.",
                        report.files, report.records
                    );
                } else {
                    println!(
                        "Moved {} record(s) to the `tandem` branch on {remote} as protocol {to_version}.\nCreated source commit {} that stops tracking .tandem/.\nNext: push it with `git push`, then run `git pull` (or `tandem migrate --adopt` if they have unpushed board changes) on your other machines.",
                        report.records,
                        report.source_commit.as_deref().unwrap_or("?")
                    );
                }
            } else if report.dry_run {
                println!(
                    "Would upgrade the board from protocol {} to {to_version} ({} file(s)).",
                    report.from_version, report.files
                );
            } else {
                match report.upgraded {
                    Some(Upgraded::Published) => println!(
                        "Upgraded the board from protocol {} to {to_version} and published it on the `tandem` branch of {remote}.\nNext: install this Tandem version on every other machine that shares this board, then run `tandem migrate` there.",
                        report.from_version
                    ),
                    Some(Upgraded::Received) => println!(
                        "Another machine already upgraded the shared board to protocol {to_version}; downloaded it."
                    ),
                    _ => println!(
                        "Upgraded the board from protocol {} to {to_version}. It is not synced to a remote, so nothing was published.",
                        report.from_version
                    ),
                }
            }
            if report.upgraded != Some(Upgraded::Received) {
                let verb = if report.dry_run {
                    "Would convert"
                } else {
                    "Converted"
                };
                println!(
                    "{verb} {} Task tag(s) to kinds.",
                    report.kinds.converted.len()
                );
                for (id, kind) in &report.kinds.converted {
                    println!("  {id} -> kind {kind}");
                }
                if !report.kinds.skipped.is_empty() {
                    println!("Left unchanged (nothing is guessed):");
                    for (id, reason) in &report.kinds.skipped {
                        println!("  {id}: {reason}");
                    }
                }
            }
        }
    }
    Ok(super::StartupRequest::Exit)
}
