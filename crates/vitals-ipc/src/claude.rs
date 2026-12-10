//! The connection to Claude Code.

use serde::{Deserialize, Serialize};

/// The names the core registers in `invoke_handler` and the window calls.
pub mod command {
    pub const CLAUDE_STATUS: &str = "claude_status";
    pub const CLAUDE_CONNECT: &str = "claude_connect";
}

/// Whether Claude Code is here and reads this panel's MCP server.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClaudeStatus {
    /// `claude` was found on this PC
    pub has_cli: bool,
    /// `pc-health` is in the user's MCP servers of Claude Code
    pub is_connected: bool,
    /// What a status line script runs for the line of Vitals
    pub status_command: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ConnectOutcome {
    Done,
    NoCli,
    Failed,
}
