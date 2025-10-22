use crate::{PlmAuthor, PlmComment, PlmIssue, Project, PLM};
use anyhow::Context;
use async_trait::async_trait;
use gitlab::{
    api::{
        self,
        issues::{IssueState, ProjectIssues},
        projects::{self, issues::notes::IssueNotes},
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

    async fn fetch_issue_comments(&self, project_id: &str, issue_iid: u64) -> anyhow::Result<Vec<PlmComment>> {
        let client = self
            .client
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("GitLab client not initialized"))?;

        let endpoint = IssueNotes::builder()
            .project(project_id)
            .issue(issue_iid)
            .build()
            .map_err(|e| anyhow::anyhow!("Failed to build IssueNotes endpoint: {}", e))?;

        let notes: Vec<Value> = endpoint.query_async(client).await
            .with_context(|| format!("Failed to fetch notes for issue {} in project {}", issue_iid, project_id))?;

        let mut comments = Vec::new();
        for note_value in notes {
            if let Ok(comment) = self.convert_gitlab_note_to_comment(note_value) {
                comments.push(comment);
            }
        }

        Ok(comments)
    }

    fn convert_gitlab_note_to_comment(&self, note_value: Value) -> anyhow::Result<PlmComment> {
        let obj = note_value
            .as_object()
            .ok_or_else(|| anyhow::anyhow!("Failed to convert note to object"))?;

        let id = obj
            .get("id")
            .and_then(|n| n.as_u64())
            .ok_or_else(|| anyhow::anyhow!("'id' field is missing or not a number"))?
            .to_string();

        let body = obj
            .get("body")
            .and_then(|b| b.as_str())
            .map(|b| b.to_string());

        let created_at = obj
            .get("created_at")
            .and_then(|ca| ca.as_str())
            .ok_or_else(|| anyhow::anyhow!("'created_at' field is missing or not a string"))?
            .to_string();

        let updated_at = obj
            .get("updated_at")
            .and_then(|ua| ua.as_str())
            .map(|ua| ua.to_string());

        let author = obj
            .get("author")
            .and_then(|author| PlmAuthor::try_from_gitlab(author.clone()).ok())
            .unwrap_or_default();

        // Check if this is a system note (not a user comment)
        let system = obj
            .get("system")
            .and_then(|s| s.as_bool())
            .unwrap_or(false);

        // Skip system notes as they're not user comments
        if system {
            return Err(anyhow::anyhow!("Skipping system note"));
        }

        Ok(PlmComment {
            id: id.clone(),
            node_id: format!("gitlab_note_{id}"),
            url: format!("{}/issues/{}/notes/{}", self.host, obj.get("noteable_iid").and_then(|iid| iid.as_u64()).unwrap_or(0), id),
            html_url: format!("{}/issues/{}/notes/{}", self.host, obj.get("noteable_iid").and_then(|iid| iid.as_u64()).unwrap_or(0), id),
            body: body.clone(),
            body_text: body.clone(),
            body_html: body,
            user: author,
            created_at,
            updated_at,
            reactions: vec![], // GitLab doesn't have reactions on comments in the same way
        })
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
        let project = Project::try_from_gitlab(project)?;

        // println!("{project:#?}");
        Ok(project)
    }

    async fn process_issues_in_project(&mut self, project: &mut Project) -> anyhow::Result<()> {
        let client = self
            .client
            .clone()
            .expect("Gitlab client is not initialized");

        let endpoint = ProjectIssues::builder()
            .project(format!("{}/{}", self.org, self.project))
            .state(self.state)
            .build()?;

        let issues: Vec<Value> = api::paged(
            endpoint,
            api::Pagination::Limit(self.batch_size.try_into().unwrap()),
        )
        .query_async(&client)
        .await
        .with_context(|| format!("Failed to get issues for project: {}", project.name))?;

        // println!("{issues:#?}");

        let mut processed_issues = Vec::new();
        
        for issue_value in issues {
            let mut issue = PlmIssue::try_from_gitlab(issue_value.clone())?;
            
            // Fetch comments for this issue
            let issue_iid = issue_value
                .get("iid")
                .and_then(|iid| iid.as_u64())
                .unwrap_or(0);
                
            if issue_iid > 0 {
                match self.fetch_issue_comments(project.id.as_ref().unwrap_or(&"".to_string()), issue_iid).await {
                    Ok(comments) => issue.comments = comments,
                    Err(e) => {
                        eprintln!("Warning: Failed to fetch comments for issue {}: {}", issue_iid, e);
                    }
                }
            }
            
            processed_issues.push(issue);
        }
        
        project.issues = processed_issues;

        Ok(())
    }
}
