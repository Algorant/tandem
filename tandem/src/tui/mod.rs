//! Peer terminal interface over shared application and protocol behavior.
//!
//! This module is the TUI wiring root: it composes terminal lifecycle,
//! transient state, input, reload, projection, feature, and rendering modules.
//! Durable mutations route through `app`; protocol inference and concrete
//! project-file safety remain outside the interface.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use yaml_rust2::Yaml;

use crossterm::event::{
    self, Event, KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, List, ListItem, ListState, Paragraph, Tabs, Wrap},
    Frame,
};

use crate::app;
use crate::project::rules::empty_rules;
use crate::project::write::{file_signature, FileSignature, HierarchyLock};
use crate::project::{
    display_path, yaml_mapping_value, yaml_scalar_to_string, ProjectHierarchy as HierarchyIndex,
    StoredDocument as Document, TandemProject,
};
use crate::protocol::accord::{self, status as accord_status};
use crate::protocol::config::RulesByCategory;
use crate::protocol::document::parse_field_values;
use crate::protocol::hierarchy::{DocumentLocation, ParentRelationship, TaskRole};
use crate::protocol::workflow::{
    self, resolution_outcome, workflow_states, RESOLUTION_OUTCOME_CANCELED,
    RESOLUTION_OUTCOME_COMPLETED,
};
use crate::CliError;

mod bindings;
mod board;
mod chrome;
mod decisions;
mod editor;
mod input;
mod logs;
mod pickers;
mod reload;
#[allow(
    dead_code,
    reason = "retained Review implementation is intentionally compiled pending a separate product decision"
)]
mod rules;
mod state;
mod terminal;
mod text;
mod theme;
mod validation;
mod workflow_prompt;

use bindings::{bindings_for, BindingScope};
use board::*;
use chrome::{centered_rect, rect_contains};
use decisions::DecisionsState;
use editor::{editor_command_from_env, editor_target_for_doc, run_editor_command, EditorTarget};
use pickers::{BoardPicker, WorkspacePicker, WorkspaceSummaryJob};
use reload::{ReloadFingerprint, ReloadOutcome};
use rules::RulesState;
use state::*;
use terminal::TerminalSession;
use text::markdownish_lines;
use theme::{default_tag_tone, StatusTone, TuiTheme};
use validation::ValidationPrompt;
use workflow_prompt::WorkflowPrompt;

pub(crate) fn run_tui(workspace: TandemProject, seed_paths: Vec<PathBuf>) -> Result<(), CliError> {
    if let Some(message) = app::project::historical(&workspace) {
        return Err(CliError::user(format!("cannot open the TUI: {message}")));
    }
    let mut app = TuiApp::load(workspace)?;
    for path in seed_paths {
        if let Err(error) = app
            .session_roster
            .lock()
            .expect("session roster lock")
            .add_path(&path)
        {
            let message = format!("Cannot add board {}: {}", path.display(), error.message);
            app.status = message.clone();
            app.workspace_feedback = Some(message);
        }
    }
    let result = TerminalSession::enter().and_then(|mut session| app.run(&mut session));
    app.finish_workspace_summaries();
    result
}

fn sort_documents(docs: &mut [Document], sort: BoardSort) {
    docs.sort_by(|a, b| sort.compare(a, b));
}

fn is_canceled_log(doc: &Document) -> bool {
    doc.location == DocumentLocation::Logs && resolution_outcome(doc) == RESOLUTION_OUTCOME_CANCELED
}

fn truncate(value: &str, max_chars: usize) -> String {
    let chars = value.chars().collect::<Vec<_>>();
    if chars.len() <= max_chars {
        return value.to_string();
    }
    if max_chars == 0 {
        return String::new();
    }
    let mut truncated = chars[..max_chars.saturating_sub(1)]
        .iter()
        .collect::<String>();
    truncated.push('…');
    truncated
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FocusPane {
    Board,
    Detail,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TuiView {
    Board,
    Logs,
    Rules,
    Decisions,
}

impl TuiView {
    const ALL: [Self; 4] = [Self::Board, Self::Logs, Self::Rules, Self::Decisions];

    fn from_digit(ch: char) -> Option<Self> {
        match ch {
            '1' => Some(Self::Board),
            '2' => Some(Self::Logs),
            '3' => Some(Self::Rules),
            '4' => Some(Self::Decisions),
            _ => None,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Board => "Board",
            Self::Logs => "Logs",
            Self::Rules => "Rules",
            Self::Decisions => "Decisions",
        }
    }

    fn shortcut(self) -> &'static str {
        match self {
            Self::Board => "1",
            Self::Logs => "2",
            Self::Rules => "3",
            Self::Decisions => "4",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum KeyAction {
    Continue,
    Quit,
    OpenEditor,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(
    dead_code,
    reason = "Review hit actions remain available with the retained Review implementation"
)]
enum HitAction {
    SwitchView(TuiView),
    SelectBoardView(usize),
    SelectBoardItem(usize, usize),
    ToggleBoardExpansion,
    ToggleBoardDetail,
    ToggleBoardArrangement,
    OpenFilterPicker,
    OpenValidationPicker,
    SelectPickerOption(usize),
    ActivatePicker,
    CancelPicker,
    SelectDecision(usize),
    FocusDecisionList,
    FocusDecisionDetail,
    ToggleRulePreview,
    ToggleRuleEnabled,
    FocusRuleList,
    FocusRulePreview,
    ConfirmModal,
    CancelModal,
    HelpSection(usize),
    CloseHelp,
    OpenEditor,
    ShowHelp,
    FocusDetail,
    FocusReviewList,
    SelectReviewItem(usize),
    FocusReviewDetail,
    SelectLog(usize),
    SelectRuleCategory(usize),
    SelectRuleItem(usize),
    FocusLogList,
    FocusLogDetail,
    StartLogSearch,
    ToggleFocus,
}

#[derive(Debug, Clone)]
struct HitRegion {
    rect: Rect,
    action: HitAction,
}

struct TuiApp {
    workspace: TandemProject,
    title: String,
    view: TuiView,
    states: Vec<String>,
    configured_states: Vec<String>,
    docs: Vec<Document>,
    logs: Vec<Document>,
    hierarchy: TuiHierarchySnapshot,
    log_events: logs::LogEventsById,
    rules: RulesByCategory,
    load_errors: Vec<String>,
    rules_warnings: Vec<String>,
    theme: TuiTheme,
    theme_source: String,
    theme_warnings: Vec<String>,
    /// One app-layer roster shared across replacement board-view state.
    session_roster: Arc<Mutex<app::project::SessionRoster>>,
    workspace_alias: String,
    selected_view: usize,
    selected_item: usize,
    board_filters: BoardFilters,
    board_arrangement: BoardArrangement,
    board_sort: BoardSort,
    selected_log: usize,
    focus: FocusPane,
    show_board_detail: bool,
    expanded_board_doc_id: Option<String>,
    expanded_board_hierarchy_ids: BTreeSet<String>,
    detail_scroll: u16,
    log_detail_scroll: u16,
    log_list_offset: usize,
    log_search_filter: String,
    log_filter_indexes: Option<Vec<usize>>,
    log_search_input: Option<String>,
    workspace_feedback: Option<String>,
    status: String,
    observed_status: String,
    status_updated_at: Instant,
    show_help: bool,
    help_scroll: u16,
    help_section: usize,
    board_picker: Option<BoardPicker>,
    workspace_picker: Option<WorkspacePicker>,
    workspace_summary_job: Option<WorkspaceSummaryJob>,
    workspace_summary_last_refresh: Option<Instant>,
    workspace_summary_refresh_requested: bool,
    validation_prompt: Option<ValidationPrompt>,
    workflow_prompt: Option<WorkflowPrompt>,
    rules_view: RulesState,
    decisions_view: DecisionsState,
    hits: Vec<HitRegion>,
    reload_fingerprint: ReloadFingerprint,
}

impl TuiApp {
    fn load(workspace: TandemProject) -> Result<Self, CliError> {
        let session_roster = app::project::SessionRoster::seed(workspace.clone());
        Self::load_with(workspace, Arc::new(Mutex::new(session_roster)))
    }

    fn load_with(
        workspace: TandemProject,
        session_roster: Arc<Mutex<app::project::SessionRoster>>,
    ) -> Result<Self, CliError> {
        let workspace_alias = session_roster
            .lock()
            .expect("session roster lock")
            .entries()
            .iter()
            .find(|entry| entry.project.root() == workspace.root())
            .map(|entry| entry.alias.clone())
            .unwrap_or_else(|| "Current".to_string());
        let mut app = Self {
            workspace,
            title: String::new(),
            view: TuiView::Board,
            states: Vec::new(),
            configured_states: Vec::new(),
            docs: Vec::new(),
            logs: Vec::new(),
            hierarchy: TuiHierarchySnapshot::default(),
            log_events: logs::LogEventsById::new(),
            rules: empty_rules(),
            load_errors: Vec::new(),
            rules_warnings: Vec::new(),
            theme: TuiTheme::default_dark(),
            theme_source: String::new(),
            theme_warnings: Vec::new(),
            session_roster,
            workspace_alias,
            selected_view: 0,
            selected_item: 0,
            board_filters: BoardFilters::default(),
            board_arrangement: BoardArrangement::State,
            board_sort: BoardSort::default(),
            selected_log: 0,
            focus: FocusPane::Board,
            show_board_detail: false,
            expanded_board_doc_id: None,
            expanded_board_hierarchy_ids: BTreeSet::new(),
            detail_scroll: 0,
            log_detail_scroll: 0,
            log_list_offset: 0,
            log_search_filter: String::new(),
            log_filter_indexes: None,
            log_search_input: None,
            workspace_feedback: None,
            status: String::new(),
            observed_status: String::new(),
            status_updated_at: Instant::now(),
            show_help: false,
            validation_prompt: None,
            workflow_prompt: None,
            rules_view: RulesState::default(),
            decisions_view: DecisionsState::default(),
            hits: Vec::new(),
            reload_fingerprint: ReloadFingerprint::default(),
            help_scroll: 0,
            help_section: 0,
            board_picker: None,
            workspace_picker: None,
            workspace_summary_job: None,
            workspace_summary_last_refresh: None,
            workspace_summary_refresh_requested: false,
        };
        app.reload();
        // The workspace's saved Board view applies once on open; later reloads
        // leave the session's filters alone so clearing it sticks.
        app.board_filters.hidden_tags = app.theme.board_hidden_tags().to_vec();
        app.clamp_selection();
        Ok(app)
    }

    fn run(&mut self, session: &mut TerminalSession) -> Result<(), CliError> {
        let mut redraw = true;
        loop {
            redraw |= self.poll_workspace_summaries();
            if self.workspace_picker.is_some()
                && self
                    .workspace_summary_last_refresh
                    .is_none_or(|last| last.elapsed() >= Duration::from_secs(5))
            {
                self.refresh_workspace_summaries();
            }
            redraw |= self.expire_transient_status();
            if redraw {
                session.draw_synchronized(|terminal| {
                    terminal.draw(|frame| self.draw(frame)).map(|_| ())
                })?;
                redraw = false;
            }
            if event::poll(self.next_wake_timeout())? {
                redraw = true;
                // The board is read on demand: look at the files when the user
                // acts, not on a timer.
                self.reload_if_changed();
                match event::read()? {
                    Event::Key(key) => match self.handle_key(key)? {
                        KeyAction::Continue => {}
                        KeyAction::Quit => break,
                        KeyAction::OpenEditor => self.open_selected_item_in_editor(session)?,
                    },
                    Event::Mouse(mouse) => match self.handle_mouse(mouse) {
                        KeyAction::Continue => {}
                        KeyAction::Quit => break,
                        KeyAction::OpenEditor => self.open_selected_item_in_editor(session)?,
                    },
                    Event::Resize(_, _) => {}
                    _ => {}
                }
            }
        }
        Ok(())
    }

    fn draw(&mut self, frame: &mut Frame<'_>) {
        self.hits.clear();
        let area = frame.area();
        frame.render_widget(Block::default().style(self.theme.app_style()), area);
        if area.width < 45 || area.height < 12 {
            self.draw_tiny(frame, area);
            return;
        }

        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints(vec![
                Constraint::Length(4),
                Constraint::Min(4),
                Constraint::Length(1),
            ])
            .split(area);

        self.draw_header(frame, chunks[0]);
        if self.view == TuiView::Board {
            self.draw_board(frame, chunks[1]);
        } else {
            let view_area = chunks[1];
            if self.view == TuiView::Logs {
                self.draw_logs(frame, view_area);
            } else if self.view == TuiView::Rules {
                self.draw_rules_view(frame, view_area);
            } else if self.view == TuiView::Decisions {
                self.draw_decisions_view(frame, view_area);
            } else {
                self.draw_placeholder_view(frame, view_area);
            }
        }
        self.draw_footer(frame, chunks[2]);

        if self.board_picker.is_some() {
            self.draw_board_picker(frame, area);
        }
        if self.workspace_picker.is_some() {
            self.draw_workspace_picker(frame, area);
        }

        if self.validation_prompt.is_some() {
            self.draw_validation_prompt(frame, area);
        }

        if self.workflow_prompt.is_some() {
            self.draw_workflow_prompt(frame, area);
        }

        if self.rules_prompt_active() {
            self.draw_rules_prompt(frame, area);
        }

        if self.decision_prompt_active() {
            self.draw_decision_prompt(frame, area);
        }

        if self.show_help {
            self.draw_help(frame, area);
        }
    }
}
