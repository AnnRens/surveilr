use async_trait::async_trait;
use octocrab::models::{
    issues::{Comment, Issue},
    reactions::Reaction,
    Author, IssueState, Label, Milestone,
};
use serde::Serialize;
use serde_json::Value;

mod github_plm;
mod octocrab_extension;

pub use github_plm::GithubPLM;

#[derive(Debug, Clone, Serialize)]
pub struct PlmReaction {
    pub id: String,
    pub node_id: String,
    pub user: PlmAuthor,
    pub content: String,
    pub created_at: String,
}

impl From<Reaction> for PlmReaction {
    fn from(value: Reaction) -> Self {
        PlmReaction {
            id: value.id.to_string(),
            node_id: value.node_id,
            user: value.user.into(),
            content: serde_json::to_string(&value.content).unwrap(),
            created_at: value.created_at.to_string(),
        }
    }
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

impl From<Comment> for PlmComment {
    fn from(value: Comment) -> Self {
        PlmComment {
            id: value.id.to_string(),
            node_id: value.node_id,
            url: value.url.to_string(),
            html_url: value.html_url.to_string(),
            body: value.body,
            body_text: value.body_text,
            body_html: value.body_html,
            user: value.user.into(),
            created_at: value.created_at.to_string(),
            updated_at: value.updated_at.map(|d| d.to_string()),
            reactions: vec![],
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct PlmAuthor {
    pub id: u64,
    pub login: String,
    pub email: Option<String>,
}

impl From<Author> for PlmAuthor {
    fn from(value: Author) -> Self {
        PlmAuthor {
            id: value.id.0,
            login: value.login,
            email: value.email,
        }
    }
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

impl From<Label> for PlmIssueLabel {
    fn from(value: Label) -> Self {
        PlmIssueLabel {
            id: value.id.0,
            url: value.url.to_string(),
            name: value.name,
            description: value.description,
            color: value.color,
            default: value.default,
        }
    }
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

impl From<Milestone> for PlmIssueMilestone {
    fn from(value: Milestone) -> Self {
        PlmIssueMilestone {
            id: value.id.0,
            url: value.url.to_string(),
            html_url: value.html_url.to_string(),
            title: value.title,
            open_issues: value.open_issues,
            closed_issues: value.closed_issues,
            created_at: value.created_at.to_string(),
            updated_at: value.updated_at.map(|dt| dt.to_string()),
            closed_at: value.closed_at.map(|dt| dt.to_string()),
            due_on: value.due_on.map(|dt| dt.to_string()),
        }
    }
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

impl From<Issue> for PlmIssue {
    fn from(value: Issue) -> Self {
        PlmIssue {
            issue_id: value.id.0,
            issue_number: value.number,
            state: match value.state {
                IssueState::Closed => "CLOSED".to_string(),
                IssueState::Open => "OPEN".to_string(),
                _ => todo!(),
            },
            comments_url: value.comments_url.to_string(),
            url: value.url.to_string(),
            raw_issue: serde_json::to_string_pretty(&value).unwrap(),
            title: value.title,
            user: value.user.into(),
            assigned_to: { value.assignee.map(|assignee| assignee.into()) },
            closed_at: value.closed_at.map(|ca| ca.to_string()),
            created_at: value.created_at.to_string(),
            updated_at: value.updated_at.to_string(),
            body: value.body,
            body_html: value.body_html,
            body_text: value.body_text,
            labels: value.labels.into_iter().map(|label| label.into()).collect(),
            milestone: value.milestone.map(|mt| mt.into()),
            comments: vec![],
            reactions: vec![],
        }
    }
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
