use async_trait::async_trait;
use serde::Serialize;
use serde_json::Value;

mod github_plm;
mod jira_plm;
mod octocrab_extension;

pub use github_plm::GithubPLM;
pub use jira_plm::JiraPLM;

#[derive(Debug, Clone, Serialize)]
pub struct PlmReaction {
    pub id: String,
    pub node_id: String,
    pub user: PlmAuthor,
    pub content: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct PlmComment {
    pub id: String,
    pub node_id: String,
    pub url: String,
    pub html_url: String,
    pub body: Option<String>,
    pub body_text: Option<String>,
    pub body_html: Option<String>,
    pub user: PlmAuthor,
    pub created_at: String,
    pub updated_at: Option<String>,
    pub reactions: Vec<PlmReaction>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PlmAuthor {
    pub id: u64,
    pub login: String,
    pub email: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PlmIssueLabel {
    pub id: u64,
    pub url: String,
    pub name: String,
    pub description: Option<String>,
    pub color: String,
    pub default: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct PlmIssueMilestone {
    pub id: u64,
    pub url: String,
    pub html_url: String,
    pub title: String,
    pub open_issues: Option<i64>,
    pub closed_issues: Option<i64>,
    pub created_at: String,
    pub updated_at: Option<String>,
    pub closed_at: Option<String>,
    pub due_on: Option<String>,
}

#[derive(Debug, Clone)]
pub struct PlmIssue {
    pub issue_id: u64,
    pub state: String,
    pub comments_url: String,
    pub issue_number: u64,
    pub url: String,
    pub raw_issue: String,
    pub title: String,
    pub body: Option<String>,
    pub user: PlmAuthor,
    pub assigned_to: Option<PlmAuthor>,
    pub closed_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub body_html: Option<String>,
    pub body_text: Option<String>,
    pub labels: Vec<PlmIssueLabel>,
    pub milestone: Option<PlmIssueMilestone>,
    pub comments: Vec<PlmComment>,
    pub reactions: Vec<PlmReaction>,
}

/// This a project. It represents a repo in Github, a project in Jira and the likes
#[derive(Debug, Clone)]
pub struct Project {
    pub name: String,
    pub description: Option<String>,
    pub issues: Vec<PlmIssue>,
    pub metadata: Value,
}

impl Project {
    pub fn issues(&mut self, issues: Vec<PlmIssue>) {
        self.issues = issues
    }
}

#[async_trait]
/// All products that will be supported must implement this trait
/// which stands for Product Lifecycle Management
pub trait PLM {
    /// The PLM name
    fn product_name(&self) -> String;
    /// The name of the organization or account
    fn org_name(&self) -> String;
    // Checks if progress is enabled
    fn progress(&mut self) -> bool;
    /// Initiate the provider resource, perform necessary login
    async fn init(&mut self) -> anyhow::Result<()>;
    /// Get details about a project, which represents a repo for github
    async fn project_details(&mut self) -> anyhow::Result<Project>;
    /// Get messages in that folder
    async fn process_issues_in_project(&mut self, project: &mut Project) -> anyhow::Result<()>;
}
