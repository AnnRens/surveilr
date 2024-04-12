use clap::{Args, Subcommand};
use resource_issues::IssueProviderConfig;
use serde::Serialize;

const DEFAULT_STATEDB_FS_PATH: &str = "resource-surveillance.sqlite.db";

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
}

/// Issue providers. e.g github, jira, bugzilla
#[derive(Debug, Serialize, Subcommand, Clone)]
pub enum IssueProviders {
    /// Github credentials
    Github(GithubArgs),
}

/// Ingest content from issues
#[derive(Debug, Serialize, Args, Clone)]
pub struct IngestIssuesArgs {
    /// target SQLite database
    #[arg(short='d', long, default_value = DEFAULT_STATEDB_FS_PATH, default_missing_value = "always", env="SURVEILR_STATEDB_FS_PATH")]
    pub state_db_fs_path: String,

    /// one or more globs to match as SQL files and batch execute them in alpha order
    #[arg(short = 'I', long)]
    pub state_db_init_sql: Vec<String>,

    /// Maximum number of issues to be ingested.
    #[arg(short, long, default_value = "1000")]
    pub batch_size: u64,

    /// The platform to ingest issues from. e.g github/jira/bugzilla
    #[command(subcommand)]
    pub command: IssueProviders,
}

impl From<IngestIssuesArgs> for IssueProviderConfig {
    fn from(value: IngestIssuesArgs) -> Self {
        match value.command {
            IssueProviders::Github(gh_args) => IssueProviderConfig {
                org: gh_args.org,
                repo: gh_args.repo,
                token: gh_args.token,
                batch_size: value.batch_size,
            },
        }
    }
}
