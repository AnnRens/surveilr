use crate::{PlmAuthor, PlmIssue, Project, PLM};
use anyhow::{anyhow, Context};
use async_trait::async_trait;
use gitlab::{
    api::{
        issues::{IssueState, ProjectIssues},
        projects::{self},
        AsyncQuery,
    },
    AsyncGitlab, GitlabBuilder,
};
use indicatif::ProgressBar;
use serde_json::Value;

#[derive(Debug, Clone)]
pub struct GitlabPLM {
    pub client: Option<AsyncGitlab>,
    pub host: String,
    pub token: String,
    pub project: String,
    pub org: String,
    pub batch_size: u64,
    pub state: IssueState,
    pub progress: Option<ProgressBar>,
}

impl TryFrom<Value> for Project {
    type Error = anyhow::Error;

    fn try_from(value: Value) -> Result<Self, Self::Error> {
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
}

impl TryFrom<Value> for PlmAuthor {
    type Error = anyhow::Error;

    fn try_from(value: Value) -> Result<Self, Self::Error> {
        let obj = value
            .as_object()
            .ok_or_else(|| anyhow!("Failed to convert value to plm author structure"))?;

        let id = obj
            .get("id")
            .and_then(|n| n.as_str())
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
}

impl TryFrom<Value> for PlmIssue {
    type Error = anyhow::Error;

    fn try_from(value: Value) -> Result<Self, Self::Error> {
        let obj = value
            .as_object()
            .ok_or_else(|| anyhow!("Failed to convert value to plm author structure"))?;

        let id = obj
            .get("id")
            .and_then(|n| n.as_str())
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
            .ok_or_else(|| anyhow!("'web_url' field is missing or not a string"))?
            .to_string();

        let description = obj
            .get("description")
            .and_then(|name| name.as_str())
            .map(|name| name.to_string());

        let author = obj
            .get("author")
            .and_then(|user| PlmAuthor::try_from(user.clone()).ok())
            .ok_or_else(|| {
                anyhow!("'author' field is missing or was not able to convert to PlmAuthor")
            })?;

        let assignee = obj
            .get("assignee")
            .and_then(|user| PlmAuthor::try_from(user.clone()).ok())
            .ok_or_else(|| {
                anyhow!("'assignee' field is missing or was not able to convert to PlmAuthor")
            })?;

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
            assigned_to: Some(assignee),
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
        };
        Ok(issue)
    }
}

impl GitlabPLM {
    pub fn new(host: &str, org: &str, project: &str, token: &str) -> Self {
        GitlabPLM {
            client: None,
            host: host.to_string(),
            token: token.to_string(),
            project: project.to_string(),
            org: org.to_string(),
            batch_size: 0,
            state: IssueState::Opened,
            progress: None,
        }
    }

    pub fn with_batch_size(&mut self, batch: u64) {
        self.batch_size = batch
    }

    pub fn with_progress(&mut self) {
        self.progress = Some(ProgressBar::new(self.batch_size))
    }

    pub fn with_state(&mut self, state: &str) -> &mut Self {
        let state = match state {
            "open" => IssueState::Opened,
            "closed" => IssueState::Closed,
            _ => IssueState::Opened,
        };
        self.state = state;
        self
    }
}

#[async_trait]
impl PLM for GitlabPLM {
    fn product_name(&self) -> String {
        "Gitlab".to_string()
    }

    fn org_name(&self) -> String {
        format!("{}/{}", self.host, self.org)
    }

    fn progress(&mut self) -> bool {
        self.progress.is_some()
    }

    async fn init(&mut self) -> anyhow::Result<()> {
        let client = GitlabBuilder::new(&self.host, &self.token)
            .build_async()
            .await
            .with_context(|| {
                format!(
                    "[ingest plm gitlab]: initializing gitlab instance for host: {}",
                    self.host
                )
            })?;
        self.client = Some(client);
        Ok(())
    }

    async fn project_details(&mut self) -> anyhow::Result<Project> {
        let client = self
            .client
            .clone()
            .expect("Gitlab client is not initialized");

        let endpoint = projects::Project::builder()
            .project(format!("{}/{}", self.org, self.project))
            .build()?;

        let project: Value = endpoint.query_async(&client).await?;
        let project = Project::try_from(project)?;

        println!("{project:#?}");
        Ok(project)
    }

    async fn process_issues_in_project(&mut self, project: &mut Project) -> anyhow::Result<()> {
        let client = self
            .client
            .clone()
            .expect("Gitlab client is not initialized");

        let endpoint = ProjectIssues::builder()
            .project(format!("{}/{}", self.org, self.project))
            .build()?;

        let issues: Value = endpoint
            .query_async(&client)
            .await
            .with_context(|| format!("Failed to get issues for project: {}", project.name))?;

        let issues = issues
            .as_array()
            .ok_or_else(|| anyhow!("Result of issues not an array"))?;

        project.issues = issues
            .iter()
            .map(|issue| PlmIssue::try_from(issue.clone()))
            .collect::<anyhow::Result<Vec<_>>>()?;

        println!("{issues:#?}");

        Ok(())
    }
}
