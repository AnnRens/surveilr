use anyhow::Context;
use async_trait::async_trait;
use indicatif::ProgressBar;
use octocrab::{
    models::{
        issues::{Comment, Issue},
        Author, IssueState, Label, Milestone,
    },
    Octocrab,
};
use serde::Serialize;
use serde_json::Value;

mod octocrab_extension;

#[derive(Debug, Clone, Serialize)]
pub struct PlmIssueAuthor {
    pub id: u64,
    pub login: String,
    pub email: Option<String>,
}

impl From<Author> for PlmIssueAuthor {
    fn from(value: Author) -> Self {
        PlmIssueAuthor {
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
    pub url: String,
    pub raw_issue: String,
    pub title: String,
    pub body: Option<String>,
    pub user: PlmIssueAuthor,
    pub assigned_to: Option<PlmIssueAuthor>,
    pub closed_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub body_html: Option<String>,
    pub body_text: Option<String>,
    pub labels: Vec<PlmIssueLabel>,
    pub milestone: Option<PlmIssueMilestone>,
}

impl From<Issue> for PlmIssue {
    fn from(value: Issue) -> Self {
        PlmIssue {
            issue_id: value.id.0,
            state: match value.state {
                IssueState::Closed => "CLOSED".to_string(),
                IssueState::Open => "OPEN".to_string(),
                _ => todo!(),
            },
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

#[derive(Debug, Clone)]
pub struct GithubPLM {
    pub crab: Option<Octocrab>,
    pub org: String,
    pub token: Option<String>,
    pub repo: String,
    pub batch_size: u64,
    pub progress: Option<ProgressBar>,
}

impl GithubPLM {
    pub fn new(org: &str, repo: &str, token: Option<String>) -> Self {
        GithubPLM {
            crab: None,
            org: org.to_string(),
            token,
            repo: repo.to_string(),
            batch_size: 0,
            progress: None,
        }
    }

    pub fn batch_size(&mut self, batch: u64) {
        self.batch_size = batch
    }

    pub fn with_progress(&mut self) {
        self.progress = Some(ProgressBar::new(self.batch_size))
    }

    async fn list_comments_in_issue(&self, issue_number: u64) -> anyhow::Result<Vec<Comment>> {
        println!("Fetching comments for issue id: {issue_number}");
        let crab = self
            .crab
            .clone()
            .expect("Github octocrab is not initialized");

        // TODO: implement batching
        let page = crab
            .issues(&self.org, &self.repo)
            .list_comments(issue_number)
            .per_page(self.batch_size as u8)
            .send()
            .await
            .with_context(|| "[ingest issues]: Issues page builder".to_string())?;

        Ok(page.items)
    }
}

#[async_trait]
impl PLM for GithubPLM {
    fn product_name(&self) -> String {
        "Github".to_string()
    }

    fn org_name(&self) -> String {
        self.org.to_string()
    }

    async fn init(&mut self) -> anyhow::Result<()> {
        let mut builder = octocrab::Octocrab::builder();

        if let Some(token) = &self.token {
            builder = builder.personal_token(token.clone());
        }
        let crab = builder
            .build()
            .with_context(|| "[ingest issues]: Failed to create gihub builder".to_string())?;

        self.crab = Some(crab);

        Ok(())
    }

    fn progress(&mut self) -> bool {
        false
    }

    async fn project_details(&mut self) -> anyhow::Result<Project> {
        let crab = self
            .crab
            .clone()
            .expect("Github octocrab is not initialized");

        let repo = crab
            .repos(&self.org, &self.repo)
            .get()
            .await
            .with_context(|| {
                format!(
                    "[ingest issues: Failed to retrirve details about {} project]",
                    &self.repo
                )
            })?;

        let project = Project {
            metadata: serde_json::to_value(&repo)?,
            name: repo.name,
            description: repo.description,
            issues: vec![],
        };

        Ok(project)
    }

    async fn process_issues_in_project(&mut self, project: &mut Project) -> anyhow::Result<()> {
        let crab = self
            .crab
            .clone()
            .expect("Github octocrab is not initialized");

        let mut remaining = self.batch_size;
        let mut all_issues = Vec::new();
        let mut page_number = 1u32;

        while remaining > 0 {
            // max item per req is 500
            let batch_size = remaining.min(500);
            let page = crab
                .issues(&self.org, &self.repo)
                .list()
                .per_page(batch_size as u8)
                .page(page_number)
                .send()
                .await
                .with_context(|| {
                    format!("[ingest issues]: Fetching page {} of issues", page_number)
                })?;

            let issues: Vec<_> = page.items.into_iter().map(Into::into).collect();
            let fetched = issues.len();
            all_issues.extend(issues);

            if fetched < batch_size as usize {
                break;
            }

            remaining -= fetched as u64;
            page_number += 1;
        }

        project.issues(all_issues);

        Ok(())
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
