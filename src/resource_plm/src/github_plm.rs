use anyhow::Context;
use async_trait::async_trait;
use indicatif::ProgressBar;
use octocrab::{
    models::{issues::Comment, reactions::Reaction},
    Octocrab,
};

use crate::{Project, PLM};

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

    async fn list_reactions_in_issue(&self, issue_number: u64) -> anyhow::Result<Vec<Reaction>> {
        let crab = self
            .crab
            .clone()
            .expect("Github octocrab is not initialized");

        let mut all_reactions = Vec::new();
        let mut page_number = 1u32;

        // println!("Fetching reactions for issue number: {issue_number}");

        loop {
            let page = crab
                .issues(&self.org, &self.repo)
                .list_reactions(issue_number)
                .per_page(100) // Max GitHub allows
                .page(page_number)
                .send()
                .await
                .with_context(|| {
                    format!(
                        "[ingest issues]: Fetching reactions for issue {}, page {}",
                        issue_number, page_number
                    )
                })?;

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
            let page = crab
                .issues(&self.org, &self.repo)
                .list_comments(issue_number)
                .per_page(100) // Max GitHub allows
                .page(page_number)
                .send()
                .await
                .with_context(|| {
                    format!(
                        "[ingest issues]: Fetching comments for issue {}, page {}",
                        issue_number, page_number
                    )
                })?;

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
            let comments = self.list_comments_in_issue(issue.issue_number).await?;
            issue.comments = comments.into_iter().map(|c| c.into()).collect();
            let reactions = self.list_reactions_in_issue(issue.issue_number).await?;
            issue.reactions = reactions.into_iter().map(|r| r.into()).collect()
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

        // println!("Fetching issues for project: {}", project.name);

        let mut remaining = self.batch_size;
        let mut all_issues = Vec::new();
        let mut page_number = 1u32;

        while remaining > 0 {
            // max item per request is 500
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
        self.append_comments_and_reactions(project).await?;

        Ok(())
    }
}
