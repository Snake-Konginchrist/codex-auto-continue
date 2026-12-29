//! 命令行参数定义。以 `///` 书写的内容会成为帮助文本，因此使用英文。

use clap::{Parser, Subcommand};

/// Resume interrupted Codex sessions once they can continue.
#[derive(Debug, Parser)]
#[command(version, name = "codex-auto-continue")]
pub struct Cli {
    /// Print raw JSON instead of formatted text.
    #[arg(long, global = true)]
    pub json: bool,
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Start the background service.
    Start,
    /// Stop the background service. Work it is running is interrupted and resumed on next start.
    Stop,
    /// Show the service status and Codex usage.
    Status,
    /// List recent sessions. Interrupted ones are marked.
    Sessions {
        /// Show only sessions interrupted by an error.
        #[arg(long, short)]
        interrupted: bool,
    },
    /// List watched sessions.
    Tasks,
    /// Watch sessions and resume them automatically.
    Watch {
        /// Session IDs, or unique prefixes of them.
        #[arg(required = true)]
        sessions: Vec<String>,
    },
    /// Stop watching a session.
    Unwatch { session: String },
    /// Pause a watched session.
    Pause { session: String },
    /// Continue watching a paused session or one that needed attention.
    Unpause { session: String },
    /// Resume an interrupted session now instead of waiting.
    Recover { session: String },
    /// Change options of a watched session.
    Set {
        session: String,
        /// Message used to continue the session. Empty restores the default.
        #[arg(long)]
        message: Option<String>,
        /// Sessions with a higher priority are resumed first.
        #[arg(long, allow_hyphen_values = true)]
        priority: Option<i32>,
    },
    /// Show recent events.
    Log {
        #[arg(long, short = 'n', default_value_t = 30)]
        limit: u32,
    },
    /// List the models your account can use.
    Models,
    /// Show recovery results of the last 30 days.
    Stats,
    /// Send a test notification using the current settings.
    TestNotification,
    /// Show all settings, or change one.
    Config {
        /// Setting to change, for example `auto_enroll`.
        #[arg(requires = "value")]
        key: Option<String>,
        /// New value.
        value: Option<String>,
    },
    /// Manage starting the background service at login.
    #[command(subcommand)]
    Autostart(AutostartCommand),
}

#[derive(Debug, Clone, Copy, Subcommand)]
pub enum AutostartCommand {
    /// Start the service now and at every login.
    Enable,
    /// Stop the service and do not start it at login.
    Disable,
    /// Show whether the service starts at login.
    Status,
}
