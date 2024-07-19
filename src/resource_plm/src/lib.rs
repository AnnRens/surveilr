use anyhow::anyhow;
use async_trait::async_trait;
use resource::Attachment;
use serde::Serialize;
use serde_json::Value;

mod github_plm;
mod gitlab_plm;
mod jira_plm;
mod open_project;

pub use github_plm::GithubPLM;
pub use gitlab_plm::GitlabPLM;
pub use jira_plm::JiraPLM;
pub use open_project::OpenProjectPLM;

pub mod elaboration;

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
    pub id: String,
    pub login: String,
    pub email: Option<String>,
    pub name: Option<String>,
    pub url: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct PlmIssueLabel {
    pub id: Option<String>,
    pub url: Option<String>,
    pub name: String,
    pub description: Option<String>,
    pub color: Option<String>,
    pub default: Option<bool>,
}

impl From<String> for PlmIssueLabel {
    fn from(value: String) -> Self {
        PlmIssueLabel {
            id: None,
            url: None,
            name: value,
            description: None,
            color: None,
            default: None,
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

#[derive(Debug, Clone)]
pub struct PlmIssueType {
    pub avatar_id: Option<i32>,
    pub description: String,
    pub icon_url: String,
    pub id: String,
    pub name: String,
    pub subtask: bool,
    pub url: String,
}

#[derive(Debug, Clone)]
pub struct PlmIssue {
    pub issue_id: String,
    pub state: String,
    pub comments_url: Option<String>,
    pub issue_number: Option<u64>,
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
    pub issue_type: Option<PlmIssueType>,
    pub time_estimate: Option<i32>,
    pub aggregate_time_estimate: Option<i32>,
    pub time_original_estimate: Option<i32>,
    pub time_spent: Option<i32>,
    pub aggregate_time_spent: Option<i32>,
    pub aggregate_time_original_estimate: Option<i32>,
    pub workratio: Option<i32>,
    pub current_progress: Option<i32>,
    pub total_progress: Option<i32>,
    pub resolution_name: Option<String>,
    pub resolution_date: Option<String>,
    pub parent_issue_id: Option<String>,
    pub attachments: Vec<Attachment>,
}

/// This a project. It represents a repo in Github, a project in Jira and the likes
#[derive(Debug, Clone)]
pub struct Project {
    pub name: String,
    pub description: Option<String>,
    pub id: Option<String>,
    pub key: Option<String>,
    pub issues: Vec<PlmIssue>,
    pub metadata: Value,
}

impl Project {
    pub fn issues(&mut self, issues: Vec<PlmIssue>) {
        self.issues = issues
    }

    pub fn try_from_jira(value: serde_json::Value) -> anyhow::Result<Project> {
        let obj = value
            .as_object()
            .ok_or_else(|| anyhow!("Failed to convert value to project structure"))?;

        let name = obj
            .get("name")
            .and_then(|n| n.as_str())
            .ok_or_else(|| anyhow!("'name' field is missing or not a string"))?
            .to_string();

        let description = obj
            .get("description")
            .and_then(|desc| desc.as_str())
            .map(|desc| desc.to_string());

        let id = obj
            .get("id")
            .and_then(|id| id.as_str())
            .map(|id| id.to_string());

        let project = Project {
            name,
            description,
            id,
            key: None,
            issues: vec![],
            metadata: value,
        };

        Ok(project)
    }

    pub fn try_from_open_project(value: serde_json::Value) -> anyhow::Result<Project> {
        let obj = value.as_object().ok_or_else(|| {
            anyhow!("Failed to convert open project response to project structure")
        })?;

        let name = obj
            .get("name")
            .and_then(|n| n.as_str())
            .ok_or_else(|| anyhow!("'name' field is missing or not a string"))?
            .to_string();

        let description = obj
            .get("description")
            .and_then(|desc| desc["raw"].as_str())
            .map(|desc| desc.to_string());

        let id = obj
            .get("id")
            .and_then(|id| id.as_str())
            .map(|id| id.to_string());

        let project = Project {
            name,
            description,
            id,
            key: None,
            issues: vec![],
            metadata: value,
        };

        Ok(project)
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
