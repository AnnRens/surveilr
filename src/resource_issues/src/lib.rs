use anyhow::Context;
use async_trait::async_trait;
use octocrab::{
    models::{self, issues::Issue, Author, IssueState, Label, Milestone},
    Octocrab,
};
use serde::Serialize;
use serde_json::Value;

#[derive(Debug, Clone, Serialize)]
pub struct ResourceIssueAuthor {
    pub id: u64,
    pub login: String,
    pub email: Option<String>,
}

impl From<Author> for ResourceIssueAuthor {
    fn from(value: Author) -> Self {
        ResourceIssueAuthor {
            id: value.id.0,
            login: value.login,
            email: value.email,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct ResourceIssueLabel {
    pub id: u64,
    pub url: String,
    pub name: String,
    pub description: Option<String>,
    pub color: String,
    pub default: bool,
}

impl From<Label> for ResourceIssueLabel {
    fn from(value: Label) -> Self {
        ResourceIssueLabel {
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
pub struct ResourceIssueMilestone {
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

impl From<Milestone> for ResourceIssueMilestone {
    fn from(value: Milestone) -> Self {
        ResourceIssueMilestone {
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
pub struct ResourceIssue {
    pub issue_id: u64,
    pub state: String,
    pub url: String,
    pub raw_issue: String,
    pub title: String,
    pub body: Option<String>,
    pub user: ResourceIssueAuthor,
    pub assigned_to: Option<ResourceIssueAuthor>,
    pub closed_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub body_html: Option<String>,
    pub body_text: Option<String>,
    pub labels: Vec<ResourceIssueLabel>,
    pub milestone: Option<ResourceIssueMilestone>,
}

impl From<Issue> for ResourceIssue {
    fn from(value: Issue) -> Self {
        ResourceIssue {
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
    pub issues: Vec<ResourceIssue>,
    pub metadata: Value,
}

impl Project {
    pub fn issues(&mut self, issues: Vec<ResourceIssue>) {
        self.issues = issues
    }
}

#[derive(Debug, Clone)]
pub struct IssueProviderConfig {
    pub org: String,
    pub token: Option<String>,
    pub repo: String,
    pub batch_size: u64,
}

#[derive(Debug, Clone)]
pub struct GithubIssueProvider {
    pub crab: Option<Octocrab>,
    pub org: String,
    pub token: Option<String>,
    pub repo: String,
    pub batch_size: u64,
}

impl GithubIssueProvider {
    pub fn new(org: &str, repo: &str, token: Option<String>) -> Self {
        GithubIssueProvider {
            crab: None,
            org: org.to_string(),
            token,
            repo: repo.to_string(),
            batch_size: 0,
        }
    }

    pub fn batch_size(&mut self, batch: u64) {
        self.batch_size = batch
    }
}

#[async_trait]
impl ResourceIssueProvider for GithubIssueProvider {
    fn provider_name(&self) -> String {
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

        // TODO: implement batching
        let page = crab
            .issues(&self.org, &self.repo)
            .list()
            .per_page(self.batch_size as u8)
            .send()
            .await
            .with_context(|| "[ingest issues]: Issues page builder".to_string())?;

        let result = crab.all_pages::<models::issues::Issue>(page).await?;
        let result = result.into_iter().map(|issue| issue.into()).collect();

        project.issues(result);

        Ok(())
    }
}

// pub async fn provide(config: &IssueProviderConfig) -> anyhow::Result<()> {
//     let mut builder = octocrab::Octocrab::builder();

//     if let Some(token) = &config.token {
//         builder = builder.personal_token(token.clone());
//     }
//     let crab = builder
//         .build()
//         .with_context(|| "[ingest issues]: Failed to create gihub builder".to_string())?;

//     let page = crab
//         .issues(&config.org, &config.repo)
//         .list()
//         .per_page(3)
//         .send()
//         .await
//         .with_context(|| "[ingest issues]: Issues page builder".to_string())?;

//     let results = crab.all_pages::<models::issues::Issue>(page).await?;
//     println!("{results:#?}");

//     Ok(())
// }

#[async_trait]
pub trait ResourceIssueProvider {
    /// The provider name
    fn provider_name(&self) -> String;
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
