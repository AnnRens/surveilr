use anyhow::anyhow;
use async_trait::async_trait;
use resource::Attachment;
use serde::Serialize;
use serde_json::{json, Value};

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

impl PlmComment {
    pub fn try_from_open_project(value: serde_json::Value) -> anyhow::Result<Self> {
        let obj = value
            .as_object()
            .ok_or_else(|| anyhow!("Failed to convert value to plm comment structure"))?;

        let id = obj
            .get("id")
            .and_then(|n| n.as_u64())
            .ok_or_else(|| anyhow!("'id' field is missing or not a string"))?
            .to_string();

        let url = obj
            .get("_links")
            .and_then(|links| links["self"]["href"].as_str())
            .map(|name| name.to_string())
            .unwrap();

        let (raw_comment, html_comment) = obj
            .get("comment")
            .map(|comment| (comment["raw"].as_str(), comment["html"].as_str()))
            .ok_or_else(|| anyhow!("'comment' field is missing or not a string"))?;

        let created_at = obj
            .get("createdAt")
            .and_then(|n| n.as_str())
            .ok_or_else(|| anyhow!("'createdAt' field is missing or not a string"))?
            .to_string();

        Ok(PlmComment {
            id,
            node_id: String::from("-"),
            url: url.clone(),
            html_url: url,
            body: raw_comment.map(|c| c.to_string()),
            body_text: raw_comment.map(|c| c.to_string()),
            body_html: html_comment.map(|c| c.to_string()),
            user: PlmAuthor::default(),
            created_at,
            updated_at: None,
            reactions: vec![],
        })
    }
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct PlmAuthor {
    pub id: String,
    pub login: String,
    pub email: Option<String>,
    pub name: Option<String>,
    pub url: String,
}

impl PlmAuthor {
    pub fn try_from_jira(value: serde_json::Value) -> anyhow::Result<Self> {
        let obj = value
            .as_object()
            .ok_or_else(|| anyhow!("Failed to convert value to plm author structure"))?;

        let id = obj
            .get("id")
            .and_then(|n| n.as_u64())
            .ok_or_else(|| anyhow!("'id' field is missing or not a string"))?
            .to_string();

        let login = obj
            .get("username")
            .and_then(|n| n.as_str())
            .ok_or_else(|| anyhow!("'username' field is missing or not a string"))?
            .to_string();

        let name = obj
            .get("name")
            .and_then(|name| name.as_str())
            .map(|name| name.to_string());

        let url = obj
            .get("web_url")
            .and_then(|n| n.as_str())
            .ok_or_else(|| anyhow!("'web_url' field is missing or not a string"))?
            .to_string();

        let user = PlmAuthor {
            id,
            login,
            email: None,
            name,
            url,
        };

        Ok(user)
    }

    pub fn try_from_open_project(value: serde_json::Value) -> anyhow::Result<Self> {
        let obj = value
            .as_object()
            .ok_or_else(|| anyhow!("Failed to convert value to plm author structure"))?;

        let id = obj
            .get("id")
            .and_then(|n| n.as_u64())
            .ok_or_else(|| anyhow!("'id' field is missing or not a string"))?
            .to_string();

        let login = obj
            .get("login")
            .and_then(|n| n.as_str())
            .ok_or_else(|| anyhow!("'login' field is missing or not a string"))?
            .to_string();

        let email = obj
            .get("email")
            .and_then(|n| n.as_str())
            .map(|e| e.to_string())
            .unwrap_or_default();

        let first_name = obj
            .get("firstName")
            .and_then(|name| name.as_str())
            .map(|name| name.to_string())
            .ok_or_else(|| anyhow!("'firstName' field is missing or not a string"))?;

        let last_name = obj
            .get("lastName")
            .and_then(|name| name.as_str())
            .map(|name| name.to_string())
            .ok_or_else(|| anyhow!("'lastName' field is missing or not a string"))?;

        let url = obj
            .get("avatar")
            .and_then(|n| n.as_str())
            .ok_or_else(|| anyhow!("'avatar' field is missing or not a string"))?
            .to_string();

        let user = PlmAuthor {
            id,
            login,
            email: Some(email),
            name: Some(format!("{first_name} {last_name}")),
            url,
        };

        Ok(user)
    }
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

impl PlmIssueType {
    pub fn try_from_open_project(value: serde_json::Value) -> anyhow::Result<Self> {
        let obj = value
            .as_object()
            .ok_or_else(|| anyhow!("Failed to convert value to plm issue type structure"))?;

        let id = obj
            .get("id")
            .and_then(|n| n.as_u64())
            .ok_or_else(|| anyhow!("'id' field is missing or not a string"))?
            .to_string();

        let name = obj
            .get("name")
            .and_then(|n| n.as_str())
            .ok_or_else(|| anyhow!("'name' field is missing or not a string"))?
            .to_string();

        let url = obj
            .get("_links")
            .and_then(|links| links["self"]["href"].as_str())
            .map(|name| name.to_string())
            .unwrap();

        Ok(PlmIssueType {
            avatar_id: None,
            description: String::from("-"),
            icon_url: String::from("-"),
            id,
            name,
            subtask: false,
            url,
        })
    }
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
    pub elaboration: serde_json::Value,
}

impl PlmIssue {
    pub fn try_from_jira(value: serde_json::Value) -> anyhow::Result<Self> {
        let obj = value
            .as_object()
            .ok_or_else(|| anyhow!("Failed to convert value to plm author structure"))?;

        let id = obj
            .get("id")
            .and_then(|n| n.as_u64())
            .ok_or_else(|| anyhow!("'issue_id' field is missing or not a string"))?
            .to_string();

        let state = obj
            .get("state")
            .and_then(|n| n.as_str())
            .ok_or_else(|| anyhow!("'state' field is missing or not a string"))?
            .to_string();

        let url = obj
            .get("web_url")
            .and_then(|n| n.as_str())
            .ok_or_else(|| anyhow!("'web_url' field is missing or not a string"))?
            .to_string();

        let title = obj
            .get("title")
            .and_then(|n| n.as_str())
            .ok_or_else(|| anyhow!("'title' field is missing or not a string"))?
            .to_string();

        let description = obj
            .get("description")
            .and_then(|name| name.as_str())
            .map(|name| name.to_string());

        let author = obj
            .get("author")
            .and_then(|user| PlmAuthor::try_from_jira(user.clone()).ok())
            .ok_or_else(|| {
                anyhow!("'author' field is missing or was not able to convert to PlmAuthor")
            })?;

        let assignee = obj
            .get("assignee")
            .and_then(|user| PlmAuthor::try_from_jira(user.clone()).ok());

        let created_at = obj
            .get("created_at")
            .and_then(|n| n.as_str())
            .ok_or_else(|| anyhow!("'created_at' field is missing or not a string"))?
            .to_string();

        let updated_at = obj
            .get("updated_at")
            .and_then(|n| n.as_str())
            .ok_or_else(|| anyhow!("'updated_at' field is missing or not a string"))?
            .to_string();

        let issue = PlmIssue {
            issue_id: id,
            state,
            comments_url: None,
            issue_number: None,
            url,
            raw_issue: value.to_string(),
            title,
            body: description,
            user: author,
            assigned_to: assignee,
            closed_at: None,
            created_at,
            updated_at,
            body_html: None,
            body_text: None,
            labels: vec![],
            milestone: None,
            comments: vec![],
            reactions: vec![],
            issue_type: None,
            time_estimate: None,
            aggregate_time_estimate: None,
            time_original_estimate: None,
            time_spent: None,
            aggregate_time_spent: None,
            aggregate_time_original_estimate: None,
            workratio: None,
            current_progress: None,
            total_progress: None,
            resolution_name: None,
            resolution_date: None,
            parent_issue_id: None,
            attachments: vec![],
            elaboration: serde_json::Value::Null,
        };
        Ok(issue)
    }

    pub fn try_from_open_project(value: serde_json::Value) -> anyhow::Result<Self> {
        let obj = value
            .as_object()
            .ok_or_else(|| anyhow!("Failed to convert work package to plm issue structure"))?;

        let id = obj
            .get("id")
            .and_then(|n| n.as_u64())
            .ok_or_else(|| anyhow!("'id' field is missing or not a string"))?
            .to_string();

        let title = obj
            .get("subject")
            .and_then(|n| n.as_str())
            .ok_or_else(|| anyhow!("subject field is missing or not a string"))?
            .to_string();

        let description = obj
            .get("description")
            .and_then(|name| name["raw"].as_str())
            .map(|name| name.to_string());

        let created_at = obj
            .get("createdAt")
            .and_then(|n| n.as_str())
            .ok_or_else(|| anyhow!("'createdAt' field is missing or not a string"))?
            .to_string();

        let updated_at = obj
            .get("updatedAt")
            .and_then(|n| n.as_str())
            .ok_or_else(|| anyhow!("'updatedAt' field is missing or not a string"))?
            .to_string();

        let url = obj
            .get("_links")
            .and_then(|links| links["self"]["href"].as_str())
            .map(|name| name.to_string())
            .unwrap();

        let issue = PlmIssue {
            issue_id: id.clone(),
            state: String::from(""),
            comments_url: None,
            issue_number: None,
            url,
            raw_issue: value.to_string(),
            title,
            body: description,
            user: PlmAuthor::default(),
            assigned_to: None,
            closed_at: None,
            created_at,
            updated_at,
            body_html: None,
            body_text: None,
            labels: vec![],
            milestone: None,
            comments: vec![],
            reactions: vec![],
            issue_type: None,
            time_estimate: None,
            aggregate_time_estimate: None,
            time_original_estimate: None,
            time_spent: None,
            aggregate_time_spent: None,
            aggregate_time_original_estimate: None,
            workratio: None,
            current_progress: None,
            total_progress: None,
            resolution_name: None,
            resolution_date: None,
            parent_issue_id: None,
            attachments: vec![],
            elaboration: json!({"issue_id": id}),
        };

        Ok(issue)
    }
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
            .and_then(|id| id.as_i64())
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
