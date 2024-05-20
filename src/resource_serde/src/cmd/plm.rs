use std::fmt::Display;

use clap::{Args, Subcommand, ValueEnum};
use serde::Serialize;

use super::imap::ExtractAttachment;

const DEFAULT_STATEDB_FS_PATH: &str = "resource-surveillance.sqlite.db";

/// The status of a github issue
#[derive(Debug, Serialize, ValueEnum, Clone, Default)]
pub enum GithubIssueStatus {
    /// All Issues
    #[default]
    All,
    /// Open issues only
    Open,
    /// Closed Issues only
    Closed,
}

impl Display for GithubIssueStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GithubIssueStatus::All => f.write_str("all"),
            GithubIssueStatus::Closed => f.write_str("closed"),
            GithubIssueStatus::Open => f.write_str("open"),
        }
    }
}

#[derive(Debug, Serialize, Args, Clone)]
pub struct GithubArgs {
    /// Organisation Name
    #[arg(short, long)]
    pub org: String,

    /// Github PAT for accessing private repositiories
    #[arg(short, long, env = "GITHUB_TOKEN")]
    pub token: Option<String>,

    /// Name of the repository to fetch issues from
    #[arg(short, long)]
    pub repo: String,

    /// Filter the github issues by state. Defaults to All
    #[arg(short, long)]
    pub state: Option<GithubIssueStatus>,
}

#[derive(Debug, Serialize, Args, Clone)]
pub struct JiraArgs {
    /// The host to fetch projects from. e.g https://issues.redhat.com
    #[arg(short, long)]
    pub org: String,

    /// API Key for accessing private instances
    #[arg(short, long, env = "JIRA_API_KEY")]
    pub key: Option<String>,

    /// Username for accessing private instances using the Basic Authentication mechanism
    #[arg(short, long, env = "JIRA_USER")]
    pub user: Option<String>,

    /// Name of the project for fetch issues from.
    #[arg(short, long)]
    pub project: String,
}

/// Issue providers. e.g github, jira, bugzilla
#[derive(Debug, Serialize, Subcommand, Clone)]
pub enum PLMProviders {
    /// Github credentials
    Github(GithubArgs),
    /// Jira Instance
    Jira(JiraArgs),
}

/// Ingest content from issues
#[derive(Debug, Serialize, Args, Clone)]
pub struct IngestPlmArgs {
    /// target SQLite database
    #[arg(short='d', long, default_value = DEFAULT_STATEDB_FS_PATH, default_missing_value = "always", env="SURVEILR_STATEDB_FS_PATH")]
    pub state_db_fs_path: String,

    /// one or more globs to match as SQL files and batch execute them in alpha order
    #[arg(short = 'I', long)]
    pub state_db_init_sql: Vec<String>,

    /// Maximum number of issues to be ingested.
    #[arg(short, long, default_value = "1000")]
    pub batch_size: u64,

    /// Extract Attachments.
    #[arg(short, long)]
    pub extract_attachments: Option<ExtractAttachment>,

    /// Display progress animation for PLM resources downloading and processing
    #[arg(long, default_value = "false")]
    pub progress: bool,

    /// The platform to ingest issues from. e.g github/jira/bugzilla
    #[command(subcommand)]
    pub command: PLMProviders,
}
