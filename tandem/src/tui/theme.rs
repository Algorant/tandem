use ratatui::style::{Color, Modifier, Style};
use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use crate::project::{display_path, TandemProject};

#[derive(Debug, Clone)]
pub(super) struct ThemeLoad {
    pub(super) theme: TuiTheme,
    pub(super) source: String,
    pub(super) warnings: Vec<String>,
}

#[derive(Debug, Default)]
struct UserThemeRegistry {
    themes: BTreeMap<String, UserTheme>,
    warnings: Vec<String>,
}

#[derive(Debug, Clone)]
struct UserTheme {
    theme: TuiTheme,
    path: PathBuf,
}

#[derive(Debug, Clone)]
struct ResolvedTheme {
    theme: TuiTheme,
    source: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum BadgeStyle {
    Muted,
    Accent,
    Text,
    Ghost,
    Solid,
}

impl BadgeStyle {
    pub(super) fn label(self, text: &str) -> String {
        match self {
            Self::Muted | Self::Solid => format!(" {text:<4} "),
            Self::Accent => format!("▏{text}"),
            Self::Text => format!("{text:<4}"),
            Self::Ghost => format!("[{text}]"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum StatusTone {
    Accent,
    Success,
    Warning,
    Error,
    Muted,
    Orange,
    Sand,
    Purple,
}

#[derive(Debug, Clone)]
pub(super) struct TuiTheme {
    name: String,
    colors: ThemeColors,
    priority: PriorityPalette,
    accord: AccordPalette,
    review: ReviewPalette,
    badge_tones: BadgeTonePalette,
    state_badges: BTreeMap<String, Color>,
    badge_style: BadgeStyle,
    badge_config: BadgeConfig,
    board_hidden_tags: Vec<String>,
    transparent_background: bool,
    no_color: bool,
}

#[derive(Debug, Clone, Default)]
struct BadgeConfig {
    disabled: BTreeSet<String>,
    tag_badges: BTreeMap<String, TagBadgeConfig>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct TagBadgeConfig {
    label: Option<String>,
    tone: StatusTone,
}

impl TagBadgeConfig {
    pub(super) fn label_for(&self, tag: &str) -> String {
        self.label
            .as_deref()
            .filter(|label| !label.trim().is_empty())
            .map(ToString::to_string)
            .unwrap_or_else(|| tag.trim().to_ascii_uppercase())
    }

    pub(super) fn tone(&self) -> StatusTone {
        self.tone
    }
}

#[derive(Debug, Clone, Copy)]
struct ThemeColors {
    background: Color,
    panel: Color,
    text: Color,
    muted: Color,
    accent: Color,
    success: Color,
    progress: Color,
    warning: Color,
    error: Color,
    border: Color,
    selected_bg: Color,
    selected_fg: Color,
}

#[derive(Debug, Clone, Copy)]
struct PriorityPalette {
    critical: Color,
    high: Color,
    medium: Color,
    low: Color,
    none: Color,
}

#[derive(Debug, Clone, Copy)]
struct AccordPalette {
    ready: Color,
    claimed: Color,
    delivered: Color,
    accepted: Color,
    rework: Color,
    failed: Color,
    blocked: Color,
    unknown: Color,
}

#[derive(Debug, Clone, Copy)]
struct ReviewPalette {
    not_ready: Color,
    pending: Color,
    accepted: Color,
    changes_requested: Color,
    rejected: Color,
    failed: Color,
    unknown: Color,
}

#[derive(Debug, Clone, Copy)]
struct BadgeTonePalette {
    orange: Color,
    sand: Color,
    purple: Color,
}

impl TuiTheme {
    pub(super) fn default_dark() -> Self {
        Self {
            name: "default-dark".to_string(),
            colors: ThemeColors {
                background: Color::Rgb(12, 14, 18),
                panel: Color::Rgb(22, 25, 31),
                text: Color::Rgb(229, 231, 235),
                muted: Color::Rgb(107, 114, 128),
                accent: Color::Rgb(56, 189, 248),
                success: Color::Rgb(74, 222, 128),
                progress: Color::Rgb(74, 222, 128),
                warning: Color::Rgb(250, 204, 21),
                error: Color::Rgb(248, 113, 113),
                border: Color::Rgb(55, 65, 81),
                selected_bg: Color::Rgb(31, 41, 55),
                selected_fg: Color::Rgb(255, 255, 255),
            },
            priority: PriorityPalette {
                critical: Color::Rgb(239, 68, 68),
                high: Color::Rgb(248, 113, 113),
                medium: Color::Rgb(96, 165, 250),
                low: Color::Rgb(74, 222, 128),
                none: Color::Rgb(107, 114, 128),
            },
            accord: AccordPalette {
                ready: Color::Rgb(250, 204, 21),
                claimed: Color::Rgb(56, 189, 248),
                delivered: Color::Rgb(192, 132, 252),
                accepted: Color::Rgb(74, 222, 128),
                rework: Color::Rgb(251, 146, 60),
                failed: Color::Rgb(248, 113, 113),
                blocked: Color::Rgb(239, 68, 68),
                unknown: Color::Rgb(107, 114, 128),
            },
            review: ReviewPalette {
                not_ready: Color::Rgb(107, 114, 128),
                pending: Color::Rgb(250, 204, 21),
                accepted: Color::Rgb(74, 222, 128),
                changes_requested: Color::Rgb(251, 146, 60),
                rejected: Color::Rgb(248, 113, 113),
                failed: Color::Rgb(248, 113, 113),
                unknown: Color::Rgb(107, 114, 128),
            },
            badge_tones: BadgeTonePalette {
                orange: Color::Rgb(251, 146, 60),
                sand: Color::Rgb(214, 185, 140),
                purple: Color::Rgb(192, 132, 252),
            },
            state_badges: BTreeMap::new(),
            badge_style: BadgeStyle::Muted,
            badge_config: BadgeConfig::default(),
            board_hidden_tags: Vec::new(),
            transparent_background: false,
            no_color: false,
        }
    }

    pub(super) fn verdigris() -> Self {
        Self {
            name: "verdigris".to_string(),
            colors: ThemeColors {
                background: Color::Rgb(29, 32, 33),
                panel: Color::Rgb(34, 37, 38),
                text: Color::Rgb(235, 219, 178),
                muted: Color::Rgb(146, 131, 116),
                accent: Color::Rgb(142, 192, 124),
                success: Color::Rgb(142, 192, 124),
                progress: Color::Rgb(142, 192, 124),
                warning: Color::Rgb(230, 191, 134),
                error: Color::Rgb(227, 111, 99),
                border: Color::Rgb(102, 92, 84),
                selected_bg: Color::Rgb(39, 42, 43),
                selected_fg: Color::Rgb(251, 241, 199),
            },
            priority: PriorityPalette {
                critical: Color::Rgb(227, 111, 99),
                high: Color::Rgb(227, 111, 99),
                medium: Color::Rgb(131, 165, 152),
                low: Color::Rgb(142, 192, 124),
                none: Color::Rgb(146, 131, 116),
            },
            accord: AccordPalette {
                ready: Color::Rgb(230, 191, 134),
                claimed: Color::Rgb(131, 165, 152),
                delivered: Color::Rgb(142, 192, 124),
                accepted: Color::Rgb(104, 157, 106),
                rework: Color::Rgb(230, 191, 134),
                failed: Color::Rgb(227, 111, 99),
                blocked: Color::Rgb(227, 111, 99),
                unknown: Color::Rgb(146, 131, 116),
            },
            review: ReviewPalette {
                not_ready: Color::Rgb(112, 118, 74),
                pending: Color::Rgb(230, 191, 134),
                accepted: Color::Rgb(142, 192, 124),
                changes_requested: Color::Rgb(230, 191, 134),
                rejected: Color::Rgb(227, 111, 99),
                failed: Color::Rgb(227, 111, 99),
                unknown: Color::Rgb(146, 131, 116),
            },
            badge_tones: BadgeTonePalette {
                orange: Color::Rgb(201, 111, 61),
                sand: Color::Rgb(230, 191, 134),
                purple: Color::Rgb(173, 130, 148),
            },
            state_badges: BTreeMap::new(),
            badge_style: BadgeStyle::Muted,
            badge_config: BadgeConfig::default(),
            board_hidden_tags: Vec::new(),
            transparent_background: false,
            no_color: false,
        }
    }

    fn built_in(name: &str) -> Option<Self> {
        match normalized(name).as_str() {
            "default-dark" => Some(Self::default_dark()),
            "verdigris" => Some(Self::verdigris()),
            _ => None,
        }
    }

    fn built_in_names() -> &'static [&'static str] {
        &["default-dark", "verdigris"]
    }

    pub(super) fn load_for_workspace(workspace: &TandemProject) -> ThemeLoad {
        let no_color =
            env::var_os("NO_COLOR").is_some() || env::var_os("TANDEM_NO_COLOR").is_some();
        Self::load_for_workspace_with_options(
            workspace,
            user_theme_dir_from_env(),
            user_config_path_from_env(),
            no_color,
        )
    }

    fn load_for_workspace_with_options(
        workspace: &TandemProject,
        user_theme_dir: Option<PathBuf>,
        user_config_path: Option<PathBuf>,
        no_color: bool,
    ) -> ThemeLoad {
        let mut theme = if no_color {
            Self::no_color()
        } else {
            Self::default_dark()
        };
        let mut source = if no_color {
            "built-in terminal/no-color".to_string()
        } else {
            format!("built-in {}", theme.name)
        };
        let mut warnings = Vec::new();
        let user_themes = if no_color {
            UserThemeRegistry::default()
        } else {
            match user_theme_dir.as_deref() {
                Some(dir) => load_user_themes(dir),
                None => UserThemeRegistry::default(),
            }
        };
        warnings.extend(user_themes.warnings.clone());

        let user_config_path = user_config_path.as_deref();
        if let Some(user_config_path) = user_config_path {
            apply_theme_config_file(
                &mut theme,
                &mut source,
                &mut warnings,
                user_config_path,
                &user_themes,
                user_theme_dir.as_deref(),
                no_color,
            );
        }

        let workspace_theme = workspace_theme_path(workspace);
        apply_theme_config_file(
            &mut theme,
            &mut source,
            &mut warnings,
            &workspace_theme,
            &user_themes,
            user_theme_dir.as_deref(),
            no_color,
        );
        if let Some(user_config_path) = user_config_path {
            apply_display_config_file(&mut theme, &mut warnings, user_config_path);
            if !theme.board_hidden_tags.is_empty() {
                warnings.push(format!(
                    "Config warning: {} sets board.hide_tags, which applies per workspace only; set it in .tandem/config.toml",
                    display_path(user_config_path)
                ));
                theme.board_hidden_tags.clear();
            }
        }
        // Compatibility: older workspaces used .tandem/theme.toml for Board badge
        // display semantics. Keep reading those sections during migration, but let
        // the dedicated workspace config sidecar win when both files exist.
        apply_display_config_file(&mut theme, &mut warnings, &workspace_theme);

        let workspace_config = workspace_config_path(workspace);
        apply_display_config_file(&mut theme, &mut warnings, &workspace_config);

        ThemeLoad {
            theme,
            source,
            warnings,
        }
    }

    pub(super) fn name(&self) -> &str {
        &self.name
    }

    pub(super) fn source_label<'a>(&'a self, source: &'a str) -> &'a str {
        if source.is_empty() {
            self.name()
        } else {
            source
        }
    }

    pub(super) fn app_style(&self) -> Style {
        self.style(
            self.colors.text,
            self.background_option(self.colors.background),
            Modifier::empty(),
        )
    }

    pub(super) fn panel_style(&self) -> Style {
        self.style(
            self.colors.text,
            self.background_option(self.colors.panel),
            Modifier::empty(),
        )
    }

    pub(super) fn title_style(&self) -> Style {
        self.style(self.colors.accent, self.panel_background(), Modifier::BOLD)
    }

    pub(super) fn text_style(&self) -> Style {
        self.style(self.colors.text, self.panel_background(), Modifier::empty())
    }

    pub(super) fn muted_style(&self) -> Style {
        self.style(
            self.colors.muted,
            self.panel_background(),
            Modifier::empty(),
        )
    }

    pub(super) fn progress_style(&self) -> Style {
        self.style(
            self.colors.progress,
            self.panel_background(),
            Modifier::empty(),
        )
    }

    pub(super) fn label_style(&self) -> Style {
        self.style(self.colors.muted, self.panel_background(), Modifier::BOLD)
    }

    pub(super) fn border_style(&self, active: bool) -> Style {
        self.style(
            if active {
                self.colors.accent
            } else {
                self.colors.border
            },
            self.panel_background(),
            Modifier::empty(),
        )
    }

    pub(super) fn selected_style(&self) -> Style {
        if self.no_color {
            return Style::default().add_modifier(Modifier::BOLD | Modifier::REVERSED);
        }
        self.style(
            self.colors.selected_fg,
            Some(self.colors.selected_bg),
            Modifier::BOLD,
        )
    }

    pub(super) fn board_selected_style(&self) -> Style {
        if self.no_color {
            return Style::default().add_modifier(Modifier::BOLD);
        }
        Style::default()
    }

    pub(super) fn board_selected_title_style(&self) -> Style {
        self.style(self.colors.accent, self.panel_background(), Modifier::BOLD)
    }

    pub(super) fn board_doc_type_style(&self) -> Style {
        self.muted_style()
    }

    pub(super) fn badge_label(&self, label: &str) -> String {
        self.badge_style.label(label)
    }

    pub(super) fn badge_disabled(&self, id: &str) -> bool {
        self.badge_config
            .disabled
            .contains(&normalized_badge_id(id))
    }

    pub(super) fn tag_badge(&self, tag: &str) -> Option<&TagBadgeConfig> {
        let id = normalized_badge_id(tag);
        if id.is_empty() || self.badge_disabled(&id) || self.badge_disabled(&format!("tag:{id}")) {
            return None;
        }
        self.badge_config.tag_badges.get(&id)
    }

    pub(super) fn priority_chip_style(&self, priority: &str) -> Style {
        let color = match normalized(priority).as_str() {
            "critical" | "urgent" => self.priority.critical,
            "high" => self.priority.high,
            "medium" | "med" => self.priority.medium,
            "low" => self.priority.low,
            "" | "-" | "none" => self.priority.none,
            _ => self.priority.none,
        };
        self.chip_style(color)
    }

    pub(super) fn accord_chip_style(&self, status: &str) -> Style {
        let color = match normalized(status).as_str() {
            "ready" => self.accord.ready,
            "claimed" => self.accord.claimed,
            "delivered" => self.accord.delivered,
            "accepted" => self.accord.accepted,
            "rework" => self.accord.rework,
            "failed" => self.accord.failed,
            "blocked" => self.accord.blocked,
            _ => self.accord.unknown,
        };
        self.chip_style(color)
    }

    pub(super) fn review_chip_style(&self, status: &str) -> Style {
        let color = match normalized(status).as_str() {
            "not-ready" => self.review.not_ready,
            "pending" => self.review.pending,
            "accepted" => self.review.accepted,
            "changes-requested" => self.review.changes_requested,
            "rejected" => self.review.rejected,
            "failed" => self.review.failed,
            _ => self.review.unknown,
        };
        self.chip_style(color)
    }

    pub(super) fn state_chip_style(&self, state: &str) -> Style {
        let color = self
            .state_badges
            .get(&normalized(state))
            .copied()
            .unwrap_or(self.colors.muted);
        self.chip_style(color)
    }

    pub(super) fn progress_chip_style(&self, tone: StatusTone) -> Style {
        let color = match tone {
            StatusTone::Accent => self.colors.accent,
            StatusTone::Success => self.colors.success,
            StatusTone::Warning => self.colors.warning,
            StatusTone::Error => self.colors.error,
            StatusTone::Muted => self.colors.muted,
            StatusTone::Orange => self.badge_tones.orange,
            StatusTone::Sand => self.badge_tones.sand,
            StatusTone::Purple => self.badge_tones.purple,
        };
        self.chip_style(color)
    }

    pub(super) fn tab_style(&self) -> Style {
        self.muted_style()
    }

    pub(super) fn tab_selected_style(&self) -> Style {
        if self.no_color {
            return Style::default().add_modifier(Modifier::BOLD | Modifier::REVERSED);
        }
        self.style(
            self.colors.selected_fg,
            Some(self.colors.selected_bg),
            Modifier::BOLD,
        )
    }

    pub(super) fn state_tab_selected_style(&self) -> Style {
        self.style(
            self.colors.accent,
            self.panel_background(),
            Modifier::BOLD | Modifier::UNDERLINED,
        )
    }

    fn rule_category_color(&self, category: &str) -> Color {
        match normalized(category).as_str() {
            "always" => self.colors.success,
            "never" => self.colors.error,
            "prefer" => self.colors.warning,
            "context" => Color::Rgb(192, 132, 252),
            _ => self.colors.muted,
        }
    }

    pub(super) fn rule_category_style(&self, category: &str, selected: bool) -> Style {
        if self.no_color {
            return if selected {
                Style::default().add_modifier(Modifier::BOLD | Modifier::UNDERLINED)
            } else {
                Style::default()
            };
        }
        self.style(
            self.rule_category_color(category),
            self.panel_background(),
            if selected {
                Modifier::BOLD | Modifier::UNDERLINED
            } else {
                Modifier::empty()
            },
        )
    }

    pub(super) fn rule_row_accent_style(&self, category: &str) -> Style {
        if self.no_color {
            Style::default().add_modifier(Modifier::BOLD)
        } else {
            self.style(
                self.rule_category_color(category),
                self.panel_background(),
                Modifier::BOLD,
            )
        }
    }

    pub(super) fn rule_selected_row_style(&self) -> Style {
        if self.no_color {
            Style::default().add_modifier(Modifier::REVERSED)
        } else {
            Style::default().bg(self.colors.selected_bg)
        }
    }

    pub(super) fn status_style(&self, tone: StatusTone) -> Style {
        let color = match tone {
            StatusTone::Accent => self.colors.accent,
            StatusTone::Success => self.colors.success,
            StatusTone::Warning => self.colors.warning,
            StatusTone::Error => self.colors.error,
            StatusTone::Muted => self.colors.muted,
            StatusTone::Orange => self.badge_tones.orange,
            StatusTone::Sand => self.badge_tones.sand,
            StatusTone::Purple => self.badge_tones.purple,
        };
        self.style(color, self.panel_background(), Modifier::empty())
    }

    pub(super) fn priority_style(&self, priority: &str) -> Style {
        let color = match normalized(priority).as_str() {
            "critical" | "urgent" => self.priority.critical,
            "high" => self.priority.high,
            "medium" | "med" => self.priority.medium,
            "low" => self.priority.low,
            "" | "-" | "none" => self.priority.none,
            _ => self.priority.none,
        };
        let modifier = match normalized(priority).as_str() {
            "critical" | "urgent" | "high" => Modifier::BOLD,
            _ => Modifier::empty(),
        };
        self.style(color, self.panel_background(), modifier)
    }

    pub(super) fn accord_style(&self, status: &str) -> Style {
        let color = match normalized(status).as_str() {
            "ready" => self.accord.ready,
            "claimed" => self.accord.claimed,
            "delivered" => self.accord.delivered,
            "accepted" => self.accord.accepted,
            "rework" => self.accord.rework,
            "failed" => self.accord.failed,
            "blocked" => self.accord.blocked,
            _ => self.accord.unknown,
        };
        self.style(color, self.panel_background(), Modifier::empty())
    }

    pub(super) fn review_style(&self, status: &str) -> Style {
        let color = match normalized(status).as_str() {
            "not-ready" => self.review.not_ready,
            "pending" => self.review.pending,
            "accepted" => self.review.accepted,
            "changes-requested" => self.review.changes_requested,
            "rejected" => self.review.rejected,
            "failed" => self.review.failed,
            _ => self.review.unknown,
        };
        self.style(color, self.panel_background(), Modifier::empty())
    }

    pub(super) fn markdown_heading_style(&self) -> Style {
        self.title_style()
    }

    pub(super) fn markdown_list_style(&self) -> Style {
        self.muted_style()
    }

    pub(super) fn markdown_code_style(&self) -> Style {
        self.status_style(StatusTone::Warning)
    }

    fn style(&self, fg: Color, bg: Option<Color>, modifier: Modifier) -> Style {
        if self.no_color {
            return Style::default().add_modifier(modifier);
        }
        let style = Style::default().fg(fg).add_modifier(modifier);
        match bg {
            Some(bg) => style.bg(bg),
            None => style,
        }
    }

    fn background_option(&self, color: Color) -> Option<Color> {
        if self.transparent_background {
            None
        } else {
            Some(color)
        }
    }

    fn panel_background(&self) -> Option<Color> {
        self.background_option(self.colors.panel)
    }

    fn chip_style(&self, color: Color) -> Style {
        if self.no_color {
            return match self.badge_style {
                BadgeStyle::Text | BadgeStyle::Accent | BadgeStyle::Ghost => {
                    Style::default().add_modifier(Modifier::BOLD)
                }
                BadgeStyle::Muted | BadgeStyle::Solid => {
                    Style::default().add_modifier(Modifier::BOLD | Modifier::REVERSED)
                }
            };
        }
        match self.badge_style {
            BadgeStyle::Muted => self.style(
                self.colors.text,
                Some(mix_color(color, self.colors.panel, 0.72)),
                Modifier::empty(),
            ),
            BadgeStyle::Accent => self.style(color, self.panel_background(), Modifier::BOLD),
            BadgeStyle::Text => self.style(color, self.panel_background(), Modifier::BOLD),
            BadgeStyle::Ghost => self.style(color, self.panel_background(), Modifier::empty()),
            BadgeStyle::Solid => self.style(self.colors.background, Some(color), Modifier::BOLD),
        }
    }

    fn no_color() -> Self {
        let mut theme = Self::default_dark();
        theme.name = "terminal/no-color".to_string();
        theme.colors = ThemeColors {
            background: Color::Reset,
            panel: Color::Reset,
            text: Color::Reset,
            muted: Color::Reset,
            accent: Color::Reset,
            success: Color::Reset,
            progress: Color::Reset,
            warning: Color::Reset,
            error: Color::Reset,
            border: Color::Reset,
            selected_bg: Color::Reset,
            selected_fg: Color::Reset,
        };
        theme.priority = PriorityPalette {
            critical: Color::Reset,
            high: Color::Reset,
            medium: Color::Reset,
            low: Color::Reset,
            none: Color::Reset,
        };
        theme.accord = AccordPalette {
            ready: Color::Reset,
            claimed: Color::Reset,
            delivered: Color::Reset,
            accepted: Color::Reset,
            rework: Color::Reset,
            failed: Color::Reset,
            blocked: Color::Reset,
            unknown: Color::Reset,
        };
        theme.review = ReviewPalette {
            not_ready: Color::Reset,
            pending: Color::Reset,
            accepted: Color::Reset,
            changes_requested: Color::Reset,
            rejected: Color::Reset,
            failed: Color::Reset,
            unknown: Color::Reset,
        };
        theme.badge_tones = BadgeTonePalette {
            orange: Color::Reset,
            sand: Color::Reset,
            purple: Color::Reset,
        };
        theme.no_color = true;
        theme
    }

    fn set_transparent_background(&mut self, enabled: bool) {
        self.transparent_background = enabled;
    }

    /// Tags the workspace's saved Board view hides, from `[board] hide_tags`.
    pub(super) fn board_hidden_tags(&self) -> &[String] {
        &self.board_hidden_tags
    }

    fn set_badge_style(&mut self, style: BadgeStyle) {
        self.badge_style = style;
    }

    pub(super) fn apply_theme_content(&mut self, content: &str) -> Vec<String> {
        let mut section = String::new();
        let mut aliases = BTreeMap::new();
        let mut warnings = Vec::new();

        for (index, raw_line) in content.lines().enumerate() {
            let line_number = index + 1;
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
                continue;
            }

            if line.starts_with('[') {
                if line.ends_with(']') {
                    section = line[1..line.len() - 1].trim().to_ascii_lowercase();
                } else {
                    warnings.push(format!(
                        "Theme warning line {line_number}: malformed section header"
                    ));
                }
                continue;
            }

            let Some((raw_key, raw_value)) = line.split_once('=') else {
                warnings.push(format!(
                    "Theme warning line {line_number}: expected key = value"
                ));
                continue;
            };
            let key = raw_key.trim().to_ascii_lowercase();
            if key.is_empty() {
                warnings.push(format!("Theme warning line {line_number}: empty key"));
                continue;
            }
            let value = parse_value(raw_value);

            if section.is_empty() {
                match key.as_str() {
                    "name" => {
                        if !value.trim().is_empty() {
                            self.name = value;
                        }
                    }
                    "theme" | "base" | "builtin" | "extends" => {}
                    "transparent_background" | "transparent-background" | "transparent" => {
                        match parse_bool(&value) {
                            Some(enabled) => self.set_transparent_background(enabled),
                            None => warnings.push(format!(
                                "Theme warning line {line_number}: invalid boolean for `{key}`: use true or false"
                            )),
                        }
                    }
                    "badge_style" | "badge-style" | "badges" => match parse_badge_style(&value) {
                        Some(style) => self.set_badge_style(style),
                        None => warnings.push(format!(
                            "Theme warning line {line_number}: invalid badge style for `{key}`: use muted, accent, text, ghost, or solid"
                        )),
                    },
                    _ => warnings.push(format!(
                        "Theme warning line {line_number}: unknown root key `{key}`"
                    )),
                }
                continue;
            }

            if section == "badges" {
                if matches!(key.as_str(), "style" | "badge_style" | "badge-style") {
                    match parse_badge_style(&value) {
                        Some(style) => self.set_badge_style(style),
                        None => warnings.push(format!(
                            "Theme warning line {line_number}: invalid badge style for `{section}.{key}`: use muted, accent, text, ghost, or solid"
                        )),
                    }
                }
                // Other [badges] keys are Board display semantics and are handled by
                // apply_display_content so theme files stay focused on style.
                continue;
            }

            if section == "aliases" {
                match parse_color_with_aliases(&value, &aliases) {
                    Ok(color) => {
                        aliases.insert(normalized(&key), color);
                    }
                    Err(message) => warnings.push(format!(
                        "Theme warning line {line_number}: invalid color alias `{key}`: {message}"
                    )),
                }
                continue;
            }

            if is_display_badge_section(&section) {
                continue;
            }

            match parse_color_with_aliases(&value, &aliases) {
                Ok(color) => {
                    if !self.apply_color(&section, &key, color) {
                        warnings.push(format!(
                            "Theme warning line {line_number}: unknown theme key `{section}.{key}`"
                        ));
                    }
                }
                Err(message) => warnings.push(format!(
                    "Theme warning line {line_number}: invalid color for `{section}.{key}`: {message}"
                )),
            }
        }

        warnings
    }

    pub(super) fn apply_display_content(&mut self, content: &str) -> Vec<String> {
        let mut section = String::new();
        let mut warnings = Vec::new();

        for (index, raw_line) in content.lines().enumerate() {
            let line_number = index + 1;
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
                continue;
            }

            if line.starts_with('[') {
                if line.ends_with(']') {
                    section = line[1..line.len() - 1].trim().to_ascii_lowercase();
                } else {
                    warnings.push(format!(
                        "Config warning line {line_number}: malformed section header"
                    ));
                }
                continue;
            }

            let Some((raw_key, raw_value)) = line.split_once('=') else {
                if is_display_badge_section(&section) {
                    warnings.push(format!(
                        "Config warning line {line_number}: expected key = value"
                    ));
                }
                continue;
            };
            let key = raw_key.trim().to_ascii_lowercase();
            if key.is_empty() {
                if is_display_badge_section(&section) {
                    warnings.push(format!("Config warning line {line_number}: empty key"));
                }
                continue;
            }
            let value = parse_value(raw_value);

            if is_display_badge_list_section(&section) {
                if matches!(key.as_str(), "disabled" | "disable") {
                    self.badge_config.disabled = parse_badge_disabled_list(&value);
                } else if !matches!(key.as_str(), "style" | "badge_style" | "badge-style") {
                    warnings.push(format!(
                        "Config warning line {line_number}: unknown badge key `{section}.{key}`"
                    ));
                }
                continue;
            }

            if section == "board" {
                if matches!(key.as_str(), "hide_tags" | "hide-tags") {
                    self.board_hidden_tags = parse_hidden_tags(raw_value);
                } else {
                    warnings.push(format!(
                        "Config warning line {line_number}: unknown Board key `{section}.{key}`"
                    ));
                }
                continue;
            }

            if let Some(tag) = display_badge_tag_name(&section) {
                self.apply_tag_badge_config(
                    &section,
                    tag,
                    &key,
                    &value,
                    line_number,
                    &mut warnings,
                );
            }
        }

        warnings
    }

    fn apply_tag_badge_config(
        &mut self,
        section: &str,
        tag: &str,
        key: &str,
        value: &str,
        line_number: usize,
        warnings: &mut Vec<String>,
    ) {
        let tag_id = normalized_badge_id(tag);
        if tag_id.is_empty() {
            warnings.push(format!(
                "Config warning line {line_number}: empty badge tag name"
            ));
            return;
        }
        let config = self
            .badge_config
            .tag_badges
            .entry(tag_id.clone())
            .or_insert_with(|| TagBadgeConfig {
                label: None,
                tone: default_tag_tone(&tag_id),
            });
        match key {
            "label" => config.label = Some(value.trim().to_string()),
            "tone" => match parse_status_tone(value) {
                Some(tone) => config.tone = tone,
                None => warnings.push(format!(
                    "Config warning line {line_number}: invalid badge tone for `{section}.{key}`: use accent, success, warning, error, muted, orange, sand/beige, or purple"
                )),
            },
            _ => warnings.push(format!(
                "Config warning line {line_number}: unknown badge tag key `{section}.{key}`"
            )),
        }
    }

    fn apply_color(&mut self, section: &str, key: &str, color: Color) -> bool {
        if section == "badges.states" {
            let state = normalized(key);
            if state.is_empty() {
                return false;
            }
            self.state_badges.insert(state, color);
            return true;
        }

        match (section, key) {
            ("colors", "background") => self.colors.background = color,
            ("colors", "panel") => self.colors.panel = color,
            ("colors", "text") => self.colors.text = color,
            ("colors", "muted") => self.colors.muted = color,
            ("colors", "accent") => self.colors.accent = color,
            ("colors", "success") => self.colors.success = color,
            ("colors", "progress") => self.colors.progress = color,
            ("colors", "warning") => self.colors.warning = color,
            ("colors", "error") => self.colors.error = color,
            ("colors", "border") => self.colors.border = color,
            ("colors", "selected_bg") | ("colors", "selected-bg") => {
                self.colors.selected_bg = color
            }
            ("colors", "selected_fg") | ("colors", "selected-fg") => {
                self.colors.selected_fg = color
            }
            ("priority", "critical") => self.priority.critical = color,
            ("priority", "high") => self.priority.high = color,
            ("priority", "medium") => self.priority.medium = color,
            ("priority", "low") => self.priority.low = color,
            ("priority", "none") | ("priority", "unknown") => self.priority.none = color,
            ("badges.tones", "orange") => self.badge_tones.orange = color,
            ("badges.tones", "sand") => self.badge_tones.sand = color,
            ("badges.tones", "purple") => self.badge_tones.purple = color,
            ("badges.accord", "ready") => self.accord.ready = color,
            ("badges.accord", "claimed") => self.accord.claimed = color,
            ("badges.accord", "delivered") => self.accord.delivered = color,
            ("badges.accord", "accepted") => self.accord.accepted = color,
            ("badges.accord", "rework") => self.accord.rework = color,
            ("badges.accord", "failed") => self.accord.failed = color,
            ("badges.accord", "blocked") => self.accord.blocked = color,
            ("badges.accord", "unknown") => self.accord.unknown = color,
            ("badges.review", "not-ready") | ("badges.review", "not_ready") => {
                self.review.not_ready = color
            }
            ("badges.review", "pending") => self.review.pending = color,
            ("badges.review", "accepted") => self.review.accepted = color,
            ("badges.review", "changes-requested") | ("badges.review", "changes_requested") => {
                self.review.changes_requested = color
            }
            ("badges.review", "rejected") => self.review.rejected = color,
            ("badges.review", "failed") => self.review.failed = color,
            ("badges.review", "unknown") => self.review.unknown = color,
            _ => return false,
        }
        true
    }
}

pub(super) fn user_theme_dir_from_env() -> Option<PathBuf> {
    crate::project::user_config_dir().map(|dir| dir.join("themes"))
}

pub(super) fn user_config_path_from_env() -> Option<PathBuf> {
    crate::project::user_config_dir().map(|dir| dir.join("config.toml"))
}

pub(super) fn workspace_theme_path(project: &TandemProject) -> PathBuf {
    project.data_dir().join("theme.toml")
}

pub(super) fn workspace_config_path(project: &TandemProject) -> PathBuf {
    project.data_dir().join("config.toml")
}

fn load_user_themes(dir: &Path) -> UserThemeRegistry {
    let mut registry = UserThemeRegistry::default();
    if !dir.exists() {
        return registry;
    }

    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) => {
            registry.warnings.push(format!(
                "Theme warning: could not read user theme directory {}: {error}",
                display_path(dir)
            ));
            return registry;
        }
    };

    let mut paths = Vec::new();
    for entry in entries {
        match entry {
            Ok(entry) => {
                let path = entry.path();
                if path.extension().and_then(|value| value.to_str()) == Some("toml") {
                    paths.push(path);
                }
            }
            Err(error) => registry.warnings.push(format!(
                "Theme warning: could not inspect user theme in {}: {error}",
                display_path(dir)
            )),
        }
    }
    paths.sort();

    for path in paths {
        let Some(stem) = path.file_stem().and_then(|value| value.to_str()) else {
            registry.warnings.push(format!(
                "Theme warning: could not determine user theme name for {}",
                display_path(&path)
            ));
            continue;
        };
        let fallback_name = stem.trim().to_string();
        let content = match fs::read_to_string(&path) {
            Ok(content) => content,
            Err(error) => {
                registry.warnings.push(format!(
                    "Theme warning: could not read user theme {}: {error}",
                    display_path(&path)
                ));
                continue;
            }
        };

        let explicit_name = parse_theme_name(&content);
        let theme_name = explicit_name
            .clone()
            .filter(|name| !name.trim().is_empty())
            .unwrap_or(fallback_name);
        let key = normalized(&theme_name);
        if key.is_empty() {
            registry.warnings.push(format!(
                "Theme warning: user theme {} has an empty name",
                display_path(&path)
            ));
            continue;
        }
        if registry.themes.contains_key(&key) {
            registry.warnings.push(format!(
                "Theme warning: duplicate user theme `{theme_name}` in {}; keeping the first definition",
                display_path(&path)
            ));
            continue;
        }

        let mut theme = match parse_theme_base(&content) {
            Some(base) => match resolve_theme_reference(&base, &registry) {
                Some(resolved) => resolved.theme,
                None => {
                    registry.warnings.push(format!(
                        "Theme warning: unknown base `{base}` in user theme {}; using default-dark",
                        display_path(&path)
                    ));
                    TuiTheme::default_dark()
                }
            },
            None => TuiTheme::default_dark(),
        };
        registry.warnings.extend(prefix_theme_warnings(
            &path,
            theme.apply_theme_content(&content),
        ));
        registry.warnings.extend(prefix_config_warnings(
            &path,
            theme.apply_display_content(&content),
        ));
        if explicit_name.is_none() {
            theme.name = theme_name.clone();
        }

        registry.themes.insert(key, UserTheme { theme, path });
    }

    registry
}

fn apply_theme_config_file(
    theme: &mut TuiTheme,
    source: &mut String,
    warnings: &mut Vec<String>,
    path: &Path,
    user_themes: &UserThemeRegistry,
    user_theme_dir: Option<&Path>,
    no_color: bool,
) {
    if !path.exists() {
        return;
    }

    let content = match fs::read_to_string(path) {
        Ok(content) => content,
        Err(error) => {
            warnings.push(format!(
                "Theme warning: could not read {}: {error}",
                display_path(path)
            ));
            return;
        }
    };

    if no_color {
        if let Some(name) = parse_theme_selection(&content).or_else(|| parse_theme_name(&content)) {
            theme.name = format!("{name} (no-color)");
        }
        let current_source = source.clone();
        *source = format!("{current_source} + {}", display_path(path));
        return;
    }

    if let Some(selection) = parse_theme_selection(&content) {
        match resolve_theme_reference(&selection, user_themes) {
            Some(resolved) => {
                *theme = resolved.theme;
                *source = resolved.source;
            }
            None => warnings.push(format!(
                "Theme warning: unknown theme `{selection}`; searched built-ins [{}] and user themes{}; keeping {source}",
                TuiTheme::built_in_names().join(", "),
                user_theme_dir
                    .map(|dir| format!(" in {}", display_path(dir)))
                    .unwrap_or_default()
            )),
        }
    }

    let selected_source = source.clone();
    warnings.extend(prefix_theme_warnings(
        path,
        theme.apply_theme_content(&content),
    ));
    *source = format!("{selected_source} + {}", display_path(path));
}

fn apply_display_config_file(theme: &mut TuiTheme, warnings: &mut Vec<String>, path: &Path) {
    if !path.exists() {
        return;
    }

    let content = match fs::read_to_string(path) {
        Ok(content) => content,
        Err(error) => {
            warnings.push(format!(
                "Config warning: could not read {}: {error}",
                display_path(path)
            ));
            return;
        }
    };

    warnings.extend(prefix_config_warnings(
        path,
        theme.apply_display_content(&content),
    ));
}

fn resolve_theme_reference(name: &str, user_themes: &UserThemeRegistry) -> Option<ResolvedTheme> {
    let key = normalized(name);
    if let Some(user_theme) = user_themes.themes.get(&key) {
        return Some(ResolvedTheme {
            theme: user_theme.theme.clone(),
            source: format!(
                "user theme {} ({})",
                user_theme.theme.name(),
                display_path(&user_theme.path)
            ),
        });
    }

    TuiTheme::built_in(name).map(|theme| ResolvedTheme {
        source: format!("built-in {}", theme.name()),
        theme,
    })
}

fn prefix_theme_warnings(path: &Path, warnings: Vec<String>) -> Vec<String> {
    warnings
        .into_iter()
        .map(|warning| match warning.strip_prefix("Theme warning ") {
            Some(rest) => format!("Theme warning {}: {rest}", display_path(path)),
            None => format!("Theme warning {}: {warning}", display_path(path)),
        })
        .collect()
}

fn prefix_config_warnings(path: &Path, warnings: Vec<String>) -> Vec<String> {
    warnings
        .into_iter()
        .map(|warning| match warning.strip_prefix("Config warning ") {
            Some(rest) => format!("Config warning {}: {rest}", display_path(path)),
            None => format!("Config warning {}: {warning}", display_path(path)),
        })
        .collect()
}

fn parse_theme_selection(content: &str) -> Option<String> {
    parse_root_value(content, &["theme"]).or_else(|| parse_theme_base(content))
}

fn parse_theme_base(content: &str) -> Option<String> {
    parse_root_value(content, &["base", "builtin", "extends"])
}

fn parse_theme_name(content: &str) -> Option<String> {
    parse_root_value(content, &["name"])
}

fn parse_root_value(content: &str, keys: &[&str]) -> Option<String> {
    for line in content.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            break;
        }
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        if keys
            .iter()
            .any(|expected| key.trim().eq_ignore_ascii_case(expected))
        {
            let value = parse_value(value);
            if !value.trim().is_empty() {
                return Some(value);
            }
        }
    }
    None
}

fn parse_value(raw: &str) -> String {
    let raw = raw.trim();
    if let Some(quote @ ('"' | '\'')) = raw.chars().next() {
        let mut escaped = false;
        for (index, ch) in raw.char_indices().skip(1) {
            if escaped {
                escaped = false;
                continue;
            }
            if quote == '"' && ch == '\\' {
                escaped = true;
                continue;
            }
            if ch == quote {
                let inner = &raw[1..index];
                return inner.replace("\\\"", "\"").replace("\\'", "'");
            }
        }
    }
    if raw.starts_with('#') {
        raw.to_string()
    } else {
        raw.split('#').next().unwrap_or(raw).trim().to_string()
    }
}

fn parse_bool(value: &str) -> Option<bool> {
    match value.trim().to_ascii_lowercase().as_str() {
        "true" | "yes" | "on" | "1" => Some(true),
        "false" | "no" | "off" | "0" => Some(false),
        _ => None,
    }
}

fn parse_badge_style(value: &str) -> Option<BadgeStyle> {
    match normalized(value).as_str() {
        "muted" | "filled" | "filled-muted" => Some(BadgeStyle::Muted),
        "accent" | "accent-rail" => Some(BadgeStyle::Accent),
        "text" | "text-only" => Some(BadgeStyle::Text),
        "ghost" | "ghost-chip" => Some(BadgeStyle::Ghost),
        "solid" => Some(BadgeStyle::Solid),
        _ => None,
    }
}

pub(super) fn default_tag_tone(tag: &str) -> StatusTone {
    match normalized_badge_id(tag).as_str() {
        "bug" => StatusTone::Orange,
        "feat" => StatusTone::Sand,
        "chore" => StatusTone::Purple,
        _ => StatusTone::Accent,
    }
}

fn parse_status_tone(value: &str) -> Option<StatusTone> {
    match normalized(value).as_str() {
        "accent" | "default" | "tag" => Some(StatusTone::Accent),
        "success" | "ok" => Some(StatusTone::Success),
        "warning" | "warn" => Some(StatusTone::Warning),
        "error" | "danger" | "failed" => Some(StatusTone::Error),
        "muted" | "none" => Some(StatusTone::Muted),
        "orange" => Some(StatusTone::Orange),
        "sand" | "beige" => Some(StatusTone::Sand),
        "purple" => Some(StatusTone::Purple),
        _ => None,
    }
}

fn is_display_badge_section(section: &str) -> bool {
    is_display_badge_list_section(section) || display_badge_tag_name(section).is_some()
}

fn is_display_badge_list_section(section: &str) -> bool {
    matches!(section, "badges" | "board.badges" | "display.badges")
}

fn display_badge_tag_name(section: &str) -> Option<&str> {
    section
        .strip_prefix("badges.tags.")
        .or_else(|| section.strip_prefix("board.badges.tags."))
        .or_else(|| section.strip_prefix("display.badges.tags."))
}

fn parse_badge_disabled_list(value: &str) -> BTreeSet<String> {
    parse_string_list(value)
        .into_iter()
        .map(|item| normalized_badge_id(&item))
        .filter(|item| !item.is_empty())
        .collect()
}

/// Parses `hide_tags` from the raw TOML value. Tags may be written `"#work"`,
/// so a `#` inside the array is a tag prefix, and only text after the
/// closing bracket can be a comment.
fn parse_hidden_tags(raw: &str) -> Vec<String> {
    let raw = raw.trim();
    let mut quote = None;
    let mut end = raw.len();
    for (index, ch) in raw.char_indices() {
        match (quote, ch) {
            (None, '"' | '\'') => quote = Some(ch),
            (Some(open), _) if ch == open => quote = None,
            (None, ']') => {
                end = index + 1;
                break;
            }
            _ => {}
        }
    }
    let items = if raw.starts_with('[') {
        parse_string_list(&raw[..end])
    } else {
        vec![parse_value(raw)]
    };
    let mut tags = Vec::new();
    for tag in items {
        let tag = tag.trim_start_matches('#').trim().to_ascii_lowercase();
        if !tag.is_empty() && !tags.contains(&tag) {
            tags.push(tag);
        }
    }
    tags
}

fn parse_string_list(value: &str) -> Vec<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }
    let inner = trimmed
        .strip_prefix('[')
        .and_then(|value| value.strip_suffix(']'))
        .unwrap_or(trimmed);
    inner
        .split(',')
        .map(parse_value)
        .map(|item| item.trim().to_string())
        .filter(|item| !item.is_empty())
        .collect()
}

fn parse_color_with_aliases(
    value: &str,
    aliases: &BTreeMap<String, Color>,
) -> Result<Color, String> {
    let alias = normalized(value);
    if let Some(color) = aliases.get(&alias) {
        return Ok(*color);
    }
    parse_color(value)
}

fn parse_color(value: &str) -> Result<Color, String> {
    let value = value.trim();
    if value.is_empty() {
        return Err("empty color".to_string());
    }
    if let Some(hex) = value.strip_prefix('#') {
        return parse_hex_color(hex);
    }

    match normalized(value).as_str() {
        "reset" | "default" | "none" => Ok(Color::Reset),
        "black" => Ok(Color::Black),
        "red" => Ok(Color::Red),
        "green" => Ok(Color::Green),
        "yellow" => Ok(Color::Yellow),
        "blue" => Ok(Color::Blue),
        "magenta" => Ok(Color::Magenta),
        "cyan" => Ok(Color::Cyan),
        "gray" | "grey" => Ok(Color::Gray),
        "dark-gray" | "dark-grey" | "darkgray" | "darkgrey" => Ok(Color::DarkGray),
        "light-red" | "lightred" => Ok(Color::LightRed),
        "light-green" | "lightgreen" => Ok(Color::LightGreen),
        "light-yellow" | "lightyellow" => Ok(Color::LightYellow),
        "light-blue" | "lightblue" => Ok(Color::LightBlue),
        "light-magenta" | "lightmagenta" => Ok(Color::LightMagenta),
        "light-cyan" | "lightcyan" => Ok(Color::LightCyan),
        "white" => Ok(Color::White),
        _ => Err(format!("unsupported color `{value}`")),
    }
}

fn parse_hex_color(hex: &str) -> Result<Color, String> {
    let expanded;
    let hex = if hex.len() == 3 {
        expanded = hex.chars().flat_map(|ch| [ch, ch]).collect::<String>();
        expanded.as_str()
    } else {
        hex
    };

    if hex.len() != 6 || !hex.chars().all(|ch| ch.is_ascii_hexdigit()) {
        return Err("expected #RRGGBB or a supported color name".to_string());
    }

    let red = u8::from_str_radix(&hex[0..2], 16).map_err(|error| error.to_string())?;
    let green = u8::from_str_radix(&hex[2..4], 16).map_err(|error| error.to_string())?;
    let blue = u8::from_str_radix(&hex[4..6], 16).map_err(|error| error.to_string())?;
    Ok(Color::Rgb(red, green, blue))
}

fn mix_color(color: Color, base: Color, base_weight: f32) -> Color {
    match (color, base) {
        (Color::Rgb(r, g, b), Color::Rgb(br, bg, bb)) => {
            let base_weight = base_weight.clamp(0.0, 1.0);
            let color_weight = 1.0 - base_weight;
            Color::Rgb(
                ((r as f32 * color_weight) + (br as f32 * base_weight)).round() as u8,
                ((g as f32 * color_weight) + (bg as f32 * base_weight)).round() as u8,
                ((b as f32 * color_weight) + (bb as f32 * base_weight)).round() as u8,
            )
        }
        _ => color,
    }
}

fn normalized(value: &str) -> String {
    value.trim().to_ascii_lowercase().replace('_', "-")
}

fn normalized_badge_id(value: &str) -> String {
    normalized(value.trim().trim_start_matches('#'))
}
