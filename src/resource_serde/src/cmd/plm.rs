use std::fmt::Display;

use clap::{Args, Subcommand, ValueEnum};
use serde::Serialize;

use super::imap::ExtractAttachment;

const DEFAULT_STATEDB_FS_PATH: &str = "resource-surveillance.sqlite.db";

/// The status of a github issue
#[derive(Debug, Serialize, ValueEnum, Clone, Default)]
pub enum IssueStatus {
    /// All Issues
    #[default]
    All,
    /// Open issues only
    Open,
    /// Closed Issues only
    Closed,
}

impl Display for IssueStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            IssueStatus::All => f.write_str("all"),
            IssueStatus::Closed => f.write_str("closed"),
            IssueStatus::Open => f.write_str("open"),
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
    pub state: Option<IssueStatus>,
}

#[derive(Debug, Serialize, Args, Clone)]
pub struct GitlabArgs {
    /// The Gitlab host. e.g., gitlab.com
    #[arg(long)]
    pub host: String,

    /// The organisation name in the host. e.g, gitlab-org
    #[arg(short, long)]
    pub organization: String,

    /// Gitlab PAT for accessing private repositiories
    #[arg(short, long, env = "GITLAB_TOKEN")]
    pub token: String,

    /// Name of the project to fetch issues from
    #[arg(short, long)]
    pub project: String,

    /// Filter the gitlab issues by state. Defaults to All
    #[arg(short, long)]
    pub state: Option<IssueStatus>,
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

#[derive(Debug, Serialize, Args, Clone)]
pub struct OpenProjectArgs {
    /// The Open Project host. e.g., community.open-project.com
    #[arg(long)]
    pub host: String,

    /// Open Project Token for accessing private instances
    #[arg(short, long, env = "OPEN_PROJECT_TOKEN")]
    pub token: String,

    /// Name of the project to fetch issues from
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
    /// A Gitlab instance
    Gitlab(GitlabArgs),
    /// An Open Project Instance
    OpenProject(OpenProjectArgs),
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

    /// Enable daemon mode to periodically poll for new issues
    #[arg(long)]
    pub watch: bool,

    /// Polling interval in cron format (e.g., "0 */5 * * * * *" for every 5 minutes)
    #[arg(long, default_value = "0 */5 * * * * *")]
    pub watch_interval: String,

    /// The platform to ingest issues from. e.g github/jira/bugzilla
    #[command(subcommand)]
    pub command: PLMProviders,
}
