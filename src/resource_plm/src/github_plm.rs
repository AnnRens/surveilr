use anyhow::Context;
use async_trait::async_trait;
use indicatif::ProgressBar;
use octocrab::{
    models::{
        issues::{Comment, Issue},
        reactions::Reaction,
        Author, IssueState, Label, Milestone,
    },
    params::State,
    Octocrab,
};
use regex::Regex;
use reqwest::{header::HeaderMap, Client};
use resource::Attachment;
use sha1::{Digest, Sha1};
use std::time::Duration;
use tokio::time::sleep;

use crate::{
    PlmAuthor, PlmComment, PlmIssue, PlmIssueLabel, PlmIssueMilestone, PlmReaction, Project, PLM,
};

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

impl From<Label> for PlmIssueLabel {
    fn from(value: Label) -> Self {
        PlmIssueLabel {
            id: Some(value.id.0.to_string()),
            url: Some(value.url.to_string()),
            name: value.name,
            description: value.description,
            color: Some(value.color),
            default: Some(value.default),
        }
    }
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

impl From<Author> for PlmAuthor {
    fn from(value: Author) -> Self {
        PlmAuthor {
            id: value.id.0.to_string(),
            login: value.login,
            email: value.email,
            name: None,
            url: value.url.to_string(),
        }
    }
}

impl From<Issue> for PlmIssue {
    fn from(value: Issue) -> Self {
        PlmIssue {
            issue_id: value.id.0.to_string(),
            issue_number: Some(value.number),
            state: match value.state {
                IssueState::Closed => "CLOSED".to_string(),
                IssueState::Open => "OPEN".to_string(),
                _ => todo!(),
            },
            comments_url: Some(value.comments_url.to_string()),
            url: value.url.to_string(),
            raw_issue: serde_json::to_string_pretty(&value).unwrap(),
            title: value.title,
            user: value.user.into(),
            assigned_to: { value.assignee.map(|assignee| assignee.into()) },
            closed_at: value.closed_at.map(|ca| ca.to_string()),
            created_at: value.created_at.to_string(),
            updated_at: value.updated_at.to_string(),
            body_html: value.body_html,
            body_text: value.body_text,
            labels: value.labels.into_iter().map(|label| label.into()).collect(),
            milestone: value.milestone.map(|mt| mt.into()),
            comments: vec![],
            reactions: vec![],
            issue_type: None,
            time_estimate: None,
            time_original_estimate: None,
            time_spent: None,
            aggregate_time_estimate: None,
            aggregate_time_original_estimate: None,
            aggregate_time_spent: None,
            workratio: None,
            total_progress: None,
            current_progress: None,
            resolution_date: value.closed_at.map(|d| d.to_string()),
            resolution_name: None,
            parent_issue_id: None,
            attachments: vec![],
            body: value.body,
            elaboration: serde_json::Value::Null,
        }
    }
}

#[derive(Debug, Clone)]
pub struct GithubPLM {
    pub crab: Option<Octocrab>,
    pub org: String,
    pub token: Option<String>,
    pub repo: String,
    pub batch_size: u64,
    pub state: State,
    pub progress: Option<ProgressBar>,
}

impl GithubPLM {
    pub fn new(org: &str, repo: &str, token: Option<String>, status: &str) -> Self {
        let state = match status {
            "all" => State::All,
            "open" => State::Open,
            "closed" => State::Closed,
            _ => State::All,
        };

        GithubPLM {
            crab: None,
            org: org.to_string(),
            token,
            repo: repo.to_string(),
            batch_size: 0,
            progress: None,
            state,
        }
    }

    async fn retry_with_backoff<F, R, E>(&self, mut operation: F) -> anyhow::Result<R>
    where
        F: FnMut() -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<R, E>> + Send>>,
        E: std::fmt::Debug + std::fmt::Display + Send + Sync + 'static,
    {
        let mut delay = Duration::from_secs(1);
        const MAX_RETRIES: u32 = 5;
        
        for attempt in 1..=MAX_RETRIES {
            match operation().await {
                Ok(result) => return Ok(result),
                Err(err) => {
                    let err_str = err.to_string();
                    if err_str.contains("rate limit") || err_str.contains("429") {
                        if attempt < MAX_RETRIES {
                            eprintln!("Rate limit hit, retrying in {delay:?} (attempt {attempt}/{MAX_RETRIES})");
                            sleep(delay).await;
                            delay = std::cmp::min(delay * 2, Duration::from_secs(300)); // Cap at 5 minutes
                        } else {
                            return Err(anyhow::anyhow!("Rate limit exceeded after {MAX_RETRIES} retries: {err}"));
                        }
                    } else {
                        return Err(anyhow::anyhow!("Request failed: {err}"));
                    }
                }
            }
        }
        
        unreachable!()
    }

    pub fn batch_size(&mut self, batch: u64) {
        self.batch_size = batch
    }

    pub fn with_progress(&mut self) {
        self.progress = Some(ProgressBar::new(self.batch_size))
    }

    async fn fetch_content(&self, url: &str) -> anyhow::Result<Vec<u8>> {
        let client = Client::new();

        let mut headers = HeaderMap::new();
        if let Some(token) = &self.token {
            if !url.contains("githubusercontent.com") {
                headers.insert(
                    "Authorization",
                    format!("Bearer {token}").parse().unwrap(),
                );
            }
        }

        let response = client
            .get(url)
            .headers(headers)
            .send()
            .await
            .with_context(|| format!("[ingest plm github]: Failed to send request to: {url}"))?;

        let bytes = response.bytes().await.with_context(|| {
            format!(
                "[ingest plm github]: Failed to fetch attachment bytes for: {url}"
            )
        })?;

        Ok(bytes.to_vec())
    }

    async fn issue_attachments(&self, issue_body: &str) -> anyhow::Result<Vec<Attachment>> {
        let pattern = r"!\[.*?\]\((.*?)\)|\[.*?\]\((.*?\.(?:png|jpg|jpeg|svg|pdf|txt))\)";

        let re = Regex::new(pattern)?;

        let mut attachments = Vec::new();

        for caps in re.captures_iter(issue_body) {
            if let Some(url) = caps.get(1).or(caps.get(2)) {
                let url = url.as_str();

                // TODO: handle URLs that return 404
                let content = self.fetch_content(url).await?;

                let attachment = Attachment {
                    name: Some(url.to_string()),
                    uri: url.to_string(),
                    nature: None,
                    size: Some(content.len()),
                    checksum: {
                        let mut hasher = Sha1::new();
                        hasher.update(&content);
                        Some(format!("{:x}", hasher.finalize()))
                    },
                    content: Some(content),
                };
                attachments.push(attachment);
            }
        }

        Ok(attachments)
    }

    async fn list_reactions_in_issue(&self, issue_number: u64) -> anyhow::Result<Vec<Reaction>> {
        let crab = self
            .crab
            .clone()
            .expect("Github octocrab is not initialized");

        let mut all_reactions = Vec::new();
        let mut page_number = 1u32;

        // println!("Fetching reactions for issue number: {issue_number}");

        loop {
            let org = self.org.clone();
            let repo = self.repo.clone();
            let crab_clone = crab.clone();
            
            let page = self.retry_with_backoff(move || {
                let org = org.clone();
                let repo = repo.clone();
                let crab = crab_clone.clone();
                Box::pin(async move {
                    crab
                        .issues(&org, &repo)
                        .list_reactions(issue_number)
                        .per_page(100) // Max GitHub allows
                        .page(page_number)
                        .send()
                        .await
                        .with_context(|| {
                            format!(
                                "[ingest issues]: Fetching reactions for issue {issue_number}, page {page_number}"
                            )
                        })
                })
            }).await?;

            let reactions: Vec<_> = page.items.into_iter().collect();
            let fetched = reactions.len();
            all_reactions.extend(reactions);

            if fetched < 100 {
                break;
            }

            page_number += 1;
        }

        Ok(all_reactions)
    }

    async fn list_comments_in_issue(&self, issue_number: u64) -> anyhow::Result<Vec<Comment>> {
        let crab = self
            .crab
            .clone()
            .expect("Github octocrab is not initialized");

        let mut all_comments = Vec::new();
        let mut page_number = 1u32;

        // println!("Fetching comments for issue number: {issue_number}");

        loop {
            let org = self.org.clone();
            let repo = self.repo.clone();
            let crab_clone = crab.clone();
            
            let page = self.retry_with_backoff(move || {
                let org = org.clone();
                let repo = repo.clone();
                let crab = crab_clone.clone();
                Box::pin(async move {
                    crab
                        .issues(&org, &repo)
                        .list_comments(issue_number)
                        .per_page(100) // Max GitHub allows
                        .page(page_number)
                        .send()
                        .await
                        .with_context(|| {
                            format!(
                                "[ingest issues]: Fetching comments for issue {issue_number}, page {page_number}"
                            )
                        })
                })
            }).await?;

            let comments: Vec<_> = page.items.into_iter().collect();
            let fetched = comments.len();
            all_comments.extend(comments);

            if fetched < 100 {
                break;
            }

            page_number += 1;
        }

        Ok(all_comments)
    }

    async fn append_comments_and_reactions(&self, project: &mut Project) -> anyhow::Result<()> {
        for issue in project.issues.iter_mut() {
            if let Some(issue_number) = issue.issue_number {
                let comments = self.list_comments_in_issue(issue_number).await?;
                issue.comments = comments.into_iter().map(|c| c.into()).collect();
                let reactions = self.list_reactions_in_issue(issue_number).await?;
                issue.reactions = reactions.into_iter().map(|r| r.into()).collect()
            }

            if let Some(body) = &issue.body {
                let attachments = self.issue_attachments(body).await?;
                issue.attachments = attachments;
            }
        }

        Ok(())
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
        // Install default crypto provider for rustls
        let _ = rustls::crypto::ring::default_provider().install_default();
        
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
        self.progress.is_some()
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
            id: Some(repo.id.to_string()),
            key: None,
        };

        Ok(project)
    }

    async fn process_issues_in_project(&mut self, project: &mut Project) -> anyhow::Result<()> {
        let crab = self
            .crab
            .clone()
            .expect("Github octocrab is not initialized");

        // println!("Fetching issues for project: {}", project.name);

        let mut remaining = self.batch_size;
        let mut all_issues = Vec::new();
        let mut page_number = 1u32;

        while remaining > 0 {
            // max item per request is 500
            let batch_size = remaining.min(500);
            
            let org = self.org.clone();
            let repo = self.repo.clone();
            let state = self.state;
            let crab_clone = crab.clone();
            
            let page = self.retry_with_backoff(move || {
                let org = org.clone();
                let repo = repo.clone();
                let crab = crab_clone.clone();
                Box::pin(async move {
                    crab
                        .issues(&org, &repo)
                        .list()
                        .state(state)
                        .per_page(batch_size as u8)
                        .page(page_number)
                        .send()
                        .await
                        .with_context(|| {
                            format!("[ingest issues]: Fetching page {page_number} of issues")
                        })
                })
            }).await?;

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
        self.append_comments_and_reactions(project).await?;

        Ok(())
    }
}
