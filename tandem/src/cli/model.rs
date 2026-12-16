//! Clap derive model for the protocol 0.4.0 command surface.
//!
//! This module contains grammar only. Semantic validation remains in protocol
//! and app modules.
use clap::{Args, Parser, Subcommand, ValueEnum};
use std::path::PathBuf;

#[derive(Debug, Parser)]
#[command(name = "tandem", version, about = "Local-first project coordination")]
pub(crate) struct Cli {
    #[arg(short = 'j', long, global = true)]
    pub(crate) json: bool,
    #[command(subcommand)]
    pub(crate) command: Option<Command>,
}

#[derive(Debug, Subcommand)]
pub(crate) enum Command {
    Init(InitArgs),
    Add(AddArgs),
    Show(ShowArgs),
    Assignment(IdArgs),
    List(ListArgs),
    Search(SearchArgs),
    Update(UpdateArgs),
    Accord(AccordArgs),
    Review(ReviewArgs),
    Answer(AnswerArgs),
    Complete(CompleteArgs),
    Cancel(CancelArgs),
    /// Add or remove typed links between records
    Link(LinkArgs),
    /// Synchronize the board with the repository's `tandem` branch
    Sync(SyncArgs),
    /// Upgrade an older board: move 0.3.0 to the `tandem` branch, or convert 0.4.0 to 0.5.0
    Migrate(MigrateArgs),
    Rules(RulesArgs),
    Tui(TuiArgs),
}

#[derive(Debug, Args)]
pub(crate) struct TuiArgs {
    /// Add an existing board to this TUI session (repeatable; never persisted)
    #[arg(long = "add-workspace")]
    pub(crate) add_workspaces: Vec<PathBuf>,
}

#[derive(Debug, Args)]
pub(crate) struct SyncArgs {
    #[command(subcommand)]
    pub(crate) command: Option<SyncCommand>,
}

#[derive(Debug, Subcommand)]
pub(crate) enum SyncCommand {
    /// Show pending changes, held edits, and conflicts without network access
    Status,
    /// Resolve a sync conflict by keeping one version
    Resolve(ResolveArgs),
}

#[derive(Debug, Args)]
pub(crate) struct ResolveArgs {
    pub(crate) id: String,
    /// local: this machine's version; remote: the shared version; edited: the file as you edited it
    #[arg(long, value_enum)]
    pub(crate) keep: KeepChoice,
}

#[derive(Debug, Clone, ValueEnum)]
pub(crate) enum KeepChoice {
    Local,
    Remote,
    Edited,
}

#[derive(Debug, Args)]
pub(crate) struct MigrateArgs {
    /// Report what would change without changing anything
    #[arg(long)]
    pub(crate) dry_run: bool,
    /// Bring this machine's unpushed 0.3.0 board changes into an already migrated board
    #[arg(long)]
    pub(crate) adopt: bool,
}

#[derive(Debug, Args)]
pub(crate) struct InitArgs {
    #[arg(long, allow_hyphen_values = true)]
    pub(crate) title: Option<String>,
}

#[derive(Debug, Args)]
pub(crate) struct AddArgs {
    #[command(subcommand)]
    pub(crate) command: AddCommand,
}
#[derive(Debug, Subcommand)]
pub(crate) enum AddCommand {
    Task(Box<AddTaskArgs>),
    Decision(AddDecisionArgs),
}
#[derive(Debug, Args)]
pub(crate) struct AddTaskArgs {
    #[arg(allow_hyphen_values = true)]
    pub(crate) title: String,
    #[arg(long, allow_hyphen_values = true)]
    pub(crate) acceptance: Vec<String>,
    #[arg(long, allow_hyphen_values = true)]
    pub(crate) body: Option<String>,
    #[arg(long, allow_hyphen_values = true)]
    pub(crate) claim: Option<String>,
    #[arg(long)]
    pub(crate) kind: Option<String>,
    #[arg(long)]
    pub(crate) priority: Option<String>,
    #[arg(long)]
    pub(crate) effort: Option<String>,
    #[arg(long, action = clap::ArgAction::Append, allow_hyphen_values = true)]
    pub(crate) tag: Vec<String>,
    #[arg(long)]
    pub(crate) due_date: Option<String>,
    #[arg(long)]
    pub(crate) parent: Option<String>,
    #[arg(long, action = clap::ArgAction::Append)]
    pub(crate) blocker: Vec<String>,
    #[arg(long, action = clap::ArgAction::Append)]
    pub(crate) reference: Vec<String>,
    #[arg(long, action = clap::ArgAction::Append, allow_hyphen_values = true)]
    pub(crate) related_file: Vec<String>,
    #[arg(long, action = clap::ArgAction::Append, allow_hyphen_values = true)]
    pub(crate) constraint: Vec<String>,
    /// A `$ <command>` value is runnable; unprefixed text is a manual check.
    #[arg(long, action = clap::ArgAction::Append, allow_hyphen_values = true)]
    pub(crate) validation: Vec<String>,
}
#[derive(Debug, Args)]
pub(crate) struct AddDecisionArgs {
    #[arg(allow_hyphen_values = true)]
    pub(crate) title: String,
    #[arg(long, allow_hyphen_values = true)]
    pub(crate) body: Option<String>,
    #[arg(long, action = clap::ArgAction::Append, allow_hyphen_values = true)]
    pub(crate) decider: Vec<String>,
    #[arg(long, action = clap::ArgAction::Append)]
    pub(crate) supersedes: Vec<String>,
    #[arg(long, action = clap::ArgAction::Append)]
    pub(crate) reference: Vec<String>,
    #[arg(long, action = clap::ArgAction::Append, allow_hyphen_values = true)]
    pub(crate) tag: Vec<String>,
}

#[derive(Debug, Args)]
pub(crate) struct ShowArgs {
    #[arg(allow_hyphen_values = false)]
    pub(crate) id: String,
    /// List this record's children with state and latest activity
    // Keep `--children` after the global `--json` in generated help.
    #[arg(long, display_order = 3)]
    pub(crate) children: bool,
}

#[derive(Debug, Args)]
pub(crate) struct IdArgs {
    #[arg(allow_hyphen_values = false)]
    pub(crate) id: String,
}
#[derive(Debug, Clone, ValueEnum)]
pub(crate) enum Scope {
    Active,
    Archived,
    All,
}
#[derive(Debug, Args)]
pub(crate) struct ListArgs {
    #[arg(long, value_enum, default_value_t = Scope::Active)]
    pub(crate) scope: Scope,
    #[arg(long)]
    pub(crate) r#type: Option<String>,
    #[arg(long)]
    pub(crate) state: Option<String>,
    /// Only Tasks of this kind: epic, research, or papercut
    #[arg(long)]
    pub(crate) kind: Option<String>,
    #[arg(long)]
    pub(crate) priority: Option<String>,
    #[arg(long)]
    pub(crate) effort: Option<String>,
    #[arg(long, action = clap::ArgAction::Append)]
    pub(crate) tag: Vec<String>,
    #[arg(long)]
    pub(crate) assignee: Option<String>,
    #[arg(long)]
    pub(crate) parent: Option<String>,
    #[arg(long)]
    pub(crate) accord: Option<String>,
    #[arg(long)]
    pub(crate) decision_status: Option<String>,
    #[arg(long)]
    pub(crate) resolution: Option<String>,
    /// Only records with a link of this type (stored type or derived inverse)
    #[arg(long)]
    pub(crate) link: Option<String>,
    /// Only records linked to this record
    #[arg(long)]
    pub(crate) linked_to: Option<String>,
    #[arg(long)]
    pub(crate) limit: Option<usize>,
    /// Accepted and ignored: reads never sync, so there is no refresh to skip
    #[arg(long)]
    pub(crate) no_sync: bool,
}
#[derive(Debug, Args)]
pub(crate) struct SearchArgs {
    #[arg(allow_hyphen_values = true)]
    pub(crate) query: String,
    #[arg(long, value_enum, default_value_t = Scope::Active)]
    pub(crate) scope: Scope,
    #[arg(long)]
    pub(crate) r#type: Option<String>,
    #[arg(long)]
    pub(crate) state: Option<String>,
    /// Only Tasks of this kind: epic, research, or papercut
    #[arg(long)]
    pub(crate) kind: Option<String>,
    #[arg(long, action = clap::ArgAction::Append)]
    pub(crate) tag: Vec<String>,
    #[arg(long)]
    pub(crate) parent: Option<String>,
    #[arg(long)]
    pub(crate) limit: Option<usize>,
}
#[derive(Debug, Args)]
pub(crate) struct UpdateArgs {
    pub(crate) id: String,
    #[arg(long, allow_hyphen_values = true)]
    pub(crate) title: Option<String>,
    #[arg(long, allow_hyphen_values = true)]
    pub(crate) body: Option<String>,
    #[arg(long)]
    pub(crate) kind: Option<String>,
    #[arg(long)]
    pub(crate) priority: Option<String>,
    #[arg(long)]
    pub(crate) effort: Option<String>,
    #[arg(long)]
    pub(crate) due_date: Option<String>,
    #[arg(long)]
    pub(crate) parent: Option<String>,
    #[arg(long, action = clap::ArgAction::Append)]
    pub(crate) tag: Vec<String>,
    #[arg(long, action = clap::ArgAction::Append)]
    pub(crate) reference: Vec<String>,
    #[arg(long, action = clap::ArgAction::Append)]
    pub(crate) blocker: Vec<String>,
    #[arg(long, action = clap::ArgAction::Append, allow_hyphen_values = true)]
    pub(crate) related_file: Vec<String>,
    #[arg(long, action = clap::ArgAction::Append, allow_hyphen_values = true)]
    pub(crate) acceptance: Vec<String>,
    #[arg(long, action = clap::ArgAction::Append, allow_hyphen_values = true)]
    pub(crate) constraint: Vec<String>,
    /// A `$ <command>` value is runnable; unprefixed text is a manual check.
    #[arg(long, action = clap::ArgAction::Append, allow_hyphen_values = true)]
    pub(crate) validation: Vec<String>,
    #[arg(long)]
    pub(crate) status: Option<String>,
    #[arg(long, action = clap::ArgAction::Append, allow_hyphen_values = true)]
    pub(crate) decider: Vec<String>,
    #[arg(long, action = clap::ArgAction::Append)]
    pub(crate) supersedes: Vec<String>,
    #[arg(long, action = clap::ArgAction::Append)]
    pub(crate) clear: Vec<String>,
}

#[derive(Debug, Args)]
pub(crate) struct AccordArgs {
    #[command(subcommand)]
    pub(crate) command: AccordCommand,
}
#[derive(Debug, Subcommand)]
pub(crate) enum AccordCommand {
    Claim(ClaimArgs),
    Deliver(DeliverArgs),
    Rework(NoteArgs),
    Block(NoteArgs),
    Resume(IdArgs),
    Release(ReleaseArgs),
    Fail(NoteArgs),
}
#[derive(Debug, Args)]
pub(crate) struct ClaimArgs {
    pub(crate) id: String,
    #[arg(long, allow_hyphen_values = true)]
    pub(crate) assignee: String,
}
#[derive(Debug, Args)]
pub(crate) struct DeliverArgs {
    pub(crate) id: String,
    #[arg(long, allow_hyphen_values = true)]
    pub(crate) summary: String,
    #[arg(long, action = clap::ArgAction::Append, allow_hyphen_values = true)]
    pub(crate) evidence: Vec<String>,
    #[arg(long, action = clap::ArgAction::Append)]
    pub(crate) file_changed: Vec<String>,
}
#[derive(Debug, Args)]
pub(crate) struct NoteArgs {
    pub(crate) id: String,
    #[arg(long, allow_hyphen_values = true)]
    pub(crate) note: String,
}
#[derive(Debug, Args)]
pub(crate) struct ReleaseArgs {
    pub(crate) id: String,
    #[arg(long, allow_hyphen_values = true)]
    pub(crate) note: String,
    #[arg(long)]
    pub(crate) disposition: Option<String>,
}
#[derive(Debug, Args)]
pub(crate) struct ReviewArgs {
    pub(crate) id: String,
    #[arg(long, allow_hyphen_values = true)]
    pub(crate) criterion: Option<String>,
    #[arg(long, allow_hyphen_values = true)]
    pub(crate) note: String,
    #[arg(long)]
    pub(crate) reviewer: Option<String>,
    #[arg(long, value_parser = ["look"])]
    pub(crate) kind: Option<String>,
}
#[derive(Debug, Args)]
pub(crate) struct AnswerArgs {
    pub(crate) id: String,
    #[arg(long)]
    pub(crate) question: String,
    #[arg(long, value_parser = ["reply", "decline", "accept"])]
    pub(crate) action: String,
    #[arg(long, allow_hyphen_values = true)]
    pub(crate) note: String,
}
#[derive(Debug, Args)]
pub(crate) struct CompleteArgs {
    pub(crate) id: String,
    #[arg(long)]
    pub(crate) reviewer: Option<String>,
    /// Resolve as fixed by another record, recording a `fixed-by` link
    #[arg(long)]
    pub(crate) fixed_by: Option<String>,
    #[arg(long, allow_hyphen_values = true)]
    pub(crate) note: Option<String>,
    /// Deliver and accept a claimed or rework Task in one write (needs --evidence)
    #[arg(long, allow_hyphen_values = true)]
    pub(crate) summary: Option<String>,
    /// Delivery evidence; repeatable (needs --summary)
    #[arg(long, action = clap::ArgAction::Append, allow_hyphen_values = true)]
    pub(crate) evidence: Vec<String>,
    /// Changed file recorded with the delivery; repeatable (needs --summary)
    #[arg(long, action = clap::ArgAction::Append)]
    pub(crate) file_changed: Vec<String>,
}
#[derive(Debug, Args)]
pub(crate) struct LinkArgs {
    #[command(subcommand)]
    pub(crate) command: LinkCommand,
}
#[derive(Debug, Subcommand)]
pub(crate) enum LinkCommand {
    /// Add `<id> <type> <target>`
    Add(LinkEditArgs),
    /// Remove a stored link
    Remove(LinkEditArgs),
}
#[derive(Debug, Args)]
pub(crate) struct LinkEditArgs {
    pub(crate) id: String,
    /// relates-to, duplicates, fixed-by, fixes, or supersedes
    pub(crate) link_type: String,
    pub(crate) target: String,
}
#[derive(Debug, Args)]
pub(crate) struct CancelArgs {
    pub(crate) id: String,
    #[arg(long)]
    pub(crate) reviewer: Option<String>,
    #[arg(long, allow_hyphen_values = true)]
    pub(crate) note: String,
}
#[derive(Debug, Args)]
pub(crate) struct RulesArgs {
    #[command(subcommand)]
    pub(crate) command: RulesCommand,
}
#[derive(Debug, Subcommand)]
pub(crate) enum RulesCommand {
    /// List enabled rules; --all includes disabled rules.
    List {
        category: Option<String>,
        #[arg(long)]
        all: bool,
    },
    Enable {
        id: String,
    },
    Disable {
        id: String,
    },
    Add {
        category: String,
        #[arg(allow_hyphen_values = true)]
        text: String,
        #[arg(long)]
        source: Option<String>,
    },
    Edit {
        id: String,
        #[arg(allow_hyphen_values = true)]
        text: String,
        #[arg(long)]
        source: Option<String>,
        #[arg(long, action = clap::ArgAction::Append)]
        clear: Vec<String>,
    },
    Delete {
        id: String,
    },
}
