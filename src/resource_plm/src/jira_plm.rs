use std::vec;

use anyhow::{anyhow, Context};
use async_trait::async_trait;
use indicatif::ProgressBar;
use jira_query::{Comment, Issue, IssueType, JiraInstance, User};

use crate::{PlmAuthor, PlmComment, PlmIssue, PlmIssueLabel, PlmIssueType, Project, PLM};

impl From<jira_query::Project> for Project {
    fn from(value: jira_query::Project) -> Self {
        Project {
            name: value.name,
            description: None,
            issues: vec![],
            id: Some(value.id),
            key: Some(value.key),
            metadata: value.extra,
        }
    }
}

impl From<User> for PlmAuthor {
    fn from(value: User) -> Self {
        PlmAuthor {
            id: value.key.unwrap_or_default(),
            login: value.display_name,
            email: value.email_address,
            name: value.name,
            url: value.self_link,
        }
    }
}

impl From<IssueType> for PlmIssueType {
    fn from(value: IssueType) -> Self {
        PlmIssueType {
            avatar_id: value.avatar_id,
            description: value.description,
            icon_url: value.icon_url,
            id: value.id,
            name: value.name,
            subtask: value.subtask,
            url: value.self_link,
        }
    }
}

impl From<Comment> for PlmComment {
    fn from(value: Comment) -> Self {
        PlmComment {
            id: value.id.clone(),
            node_id: value.id,
            url: value.self_link.clone(),
            html_url: value.self_link,
            body: Some(value.body),
            body_text: None,
            body_html: None,
            user: value.update_author.into(),
            created_at: value.created.to_string(),
            updated_at: Some(value.updated.to_string()),
            reactions: vec![],
        }
    }
}

impl From<Issue> for PlmIssue {
    fn from(value: Issue) -> Self {
        PlmIssue {
            issue_id: value.id,
            // FIXME: work on creating separate status categories
            state: value.fields.status.status_category.name,
            comments_url: None,
            issue_number: None,
            url: value.self_link,
            // FIXME: check if that is the actual raw issue
            raw_issue: value.extra.to_string(),
            title: value.key,
            body: value.fields.description,
            user: value.fields.creator.into(),
            assigned_to: value.fields.assignee.map(|user| user.into()),
            closed_at: value.fields.duedate.map(|date| date.to_string()),
            created_at: value.fields.created.to_string(),
            updated_at: value.fields.updated.to_string(),
            body_html: None,
            body_text: None,
            labels: value
                .fields
                .labels
                .into_iter()
                .map(PlmIssueLabel::from)
                .collect(),
            milestone: None,
            comments: match value.fields.comment {
                None => vec![],
                Some(comments) => comments.comments.into_iter().map(|c| c.into()).collect(),
            },
            reactions: vec![],
            issue_type: Some(value.fields.issuetype.into()),
            time_estimate: value.fields.timeestimate,
            time_original_estimate: value.fields.timeoriginalestimate,
            time_spent: value.fields.timespent,
            aggregate_time_estimate: value.fields.aggregatetimeestimate,
            aggregate_time_original_estimate: value.fields.aggregatetimeoriginalestimate,
            aggregate_time_spent: value.fields.aggregatetimespent,
            workratio: Some(value.fields.workratio.try_into().unwrap()),
            total_progress: Some(value.fields.progress.total),
            current_progress: Some(value.fields.progress.progress),
            resolution_date: value.fields.resolutiondate.map(|d| d.to_string()),
            resolution_name: value.fields.resolution.map(|rs| rs.name),
            parent_issue_id: value.fields.parent.map(|p| p.id),
            attachments: vec![],
            elaboration: serde_json::Value::Null,
        }
    }
}

pub struct JiraPLM {
    pub instance: Option<JiraInstance>,
    pub host: String,
    pub api_key: Option<String>,
    pub project: String,
    pub batch_size: u64,
    pub progress: Option<ProgressBar>,
    pub email: Option<String>,
    issues: Vec<jira_query::Issue>,
}

impl JiraPLM {
    pub fn new(host: &str, api_key: Option<String>, project: &str, email: Option<String>) -> Self {
        JiraPLM {
            instance: None,
            host: host.to_string(),
            api_key,
            project: project.to_string(),
            batch_size: 0,
            progress: None,
            email,
            issues: vec![],
        }
    }

    pub fn batch_size(&mut self, batch: u64) -> &mut Self {
        self.batch_size = batch;
        self
    }

    pub fn with_progress(&mut self) {
        self.progress = Some(ProgressBar::new(self.batch_size))
    }
}

#[async_trait]
impl PLM for JiraPLM {
    fn product_name(&self) -> String {
        "Jira".to_string()
    }

    fn org_name(&self) -> String {
        self.host.to_string()
    }

    async fn init(&mut self) -> anyhow::Result<()> {
        let mut jira = JiraInstance::at(self.host.to_string())
            .with_context(|| "[ingest issues: jira]. Failed to initialize Jira instance")?
            .paginate(jira_query::Pagination::MaxResults(self.batch_size as u32));

        match (&self.api_key, &self.email) {
            (None, None) => {}
            (None, Some(_)) => {
                return Err(anyhow!(
                    "API Key must be present to use either the Basic Auth or API Key mechanism"
                ))
            }
            (Some(key), None) => {
                println!("Authenticating with the API Key mechanism");
                jira = jira.authenticate(jira_query::Auth::ApiKey(key.to_string()))
            }
            (Some(key), Some(username)) => {
                println!("Authenticating with the Basic Authentication mechanism");
                jira = jira.authenticate(jira_query::Auth::Basic {
                    user: username.to_string(),
                    password: key.to_string(),
                })
            }
        };

        self.instance = Some(jira);
        Ok(())
    }

    fn progress(&mut self) -> bool {
        self.progress.is_some()
    }

    async fn project_details(&mut self) -> anyhow::Result<Project> {
        // println!(
        //     "Fetching project details for project: {} in host: {}",
        //     &self.project, &self.host
        // );

        let jira = self
            .instance
            .as_ref()
            .expect("Failed to initialize Jira instance");

        let query = format!("project=\"{}\"", &self.project);
        // println!("{query}");

        // Because we can't get the project directly, I have to fetch the issues first.
        let issues = jira.search(&query).await?;
        // let issues = vec![jira.issue("TEST-2").await?];
        if issues.is_empty() {
            return Err(anyhow!(
                "Failed to find a project: {} in {} organization",
                &self.project,
                &self.host
            ));
        }

        if let Some(issue) = issues.first() {
            let project = issue.fields.project.clone();
            self.issues = issues;
            return Ok(project.into());
        } else {
            return Err(anyhow!(
                "Failed to find a project: {} in {} organization",
                &self.project,
                &self.host
            ));
        }
    }

    async fn process_issues_in_project(&mut self, project: &mut Project) -> anyhow::Result<()> {
        let issues = self
            .issues
            .clone()
            .into_iter()
            .map(|issue| issue.into())
            .collect();

        project.issues(issues);
        Ok(())
    }
}
