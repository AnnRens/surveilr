use anyhow::{anyhow, Context};
use async_trait::async_trait;
use indicatif::ProgressBar;
use serde_json::Value;

use crate::{open_project::OpenProjectBuilder, PlmAuthor, PlmIssue, Project, PLM};

use super::OpenProjectClient;

#[derive(Debug, Clone)]
pub struct OpenProjectPLM {
    pub client: Option<OpenProjectClient>,
    pub host: String,
    pub token: String,
    pub project: String,
    pub batch_size: u64,
    pub progress: Option<ProgressBar>,
}

impl OpenProjectPLM {
    async fn get_user(&self, href: &str) -> anyhow::Result<PlmAuthor> {
        let user_id = {
            let parts: Vec<&str> = href.split('/').collect();
            if parts.len() > 3 {
                parts[4]
            } else {
                return Err(anyhow!("User link is incorrect: {href}"));
            }
        };
        let client = self
            .client
            .clone()
            .expect("OpenProject client is not initialized");

        let user = client.get_user(user_id).await.with_context(|| {
            format!(
                "[open_project_plm]: Failed to get user: {} for project: {}",
                href, self.project
            )
        })?;

        // println!("{user:#?}");

        PlmAuthor::try_from_open_project(user)
    }

    async fn get_status(&self, href: &str) -> anyhow::Result<String> {
        let id = {
            let parts: Vec<&str> = href.split('/').collect();
            if parts.len() > 3 {
                parts[4]
            } else {
                return Err(anyhow!("Status link is incorrect: {href}"));
            }
        };

        let client = self
            .client
            .clone()
            .expect("OpenProject client is not initialized");

        let status = client.get_status(id).await.with_context(|| {
            format!(
                "[open_project_plm]: Failed to get status: {} for project: {}",
                href, self.project
            )
        })?;

        Ok(status["name"].as_str().unwrap_or("").to_string())
    }

    async fn get_work_packages(&self, links: &Value, issue: &mut PlmIssue) -> anyhow::Result<()> {
        let author_href = &links["author"]["href"]
            .as_str()
            .ok_or_else(|| anyhow!("Author's href field is missing or not a string"))?;
        let status_href = &links["status"]["href"]
            .as_str()
            .ok_or_else(|| anyhow!("status href field is missing or not a string"))?;

        issue.state = self.get_status(status_href).await.with_context(|| {
            format!(
                "[open_project_plm]: Failed to get status for work package: {}",
                issue.issue_id
            )
        })?;

        if let Some(assignee_href) = &links["assignee"]["href"].as_str() {
            issue.assigned_to = Some(self.get_user(assignee_href).await.with_context(|| {
                format!(
                    "[open_project_plm]: Failed to get assignee for work package: {}",
                    issue.issue_id
                )
            })?);
        }

        issue.user = self.get_user(author_href).await.with_context(|| {
            format!(
                "[open_project_plm]: Failed to get author for work package: {}",
                issue.issue_id
            )
        })?;
        Ok(())
    }
}

#[async_trait]
impl PLM for OpenProjectPLM {
    fn product_name(&self) -> String {
        "Open Project".to_string()
    }

    fn org_name(&self) -> String {
        format!("{}/{}", self.host, self.project)
    }

    fn progress(&mut self) -> bool {
        self.progress.is_some()
    }

    async fn init(&mut self) -> anyhow::Result<()> {
        let builder = OpenProjectBuilder::new(&self.host, &self.token);
        let client = builder
            .build()
            .await
            .with_context(|| "[open_project_plm]: Failed to initialize client")?;
        self.client = Some(client);
        Ok(())
    }

    async fn project_details(&mut self) -> anyhow::Result<Project> {
        let client = self
            .client
            .clone()
            .expect("OpenProject client is not initialized");

        let response = client
            .project_details(&self.project)
            .await
            .with_context(|| {
                format!(
                    "[open_project_plm]: Failed to get project details for {}",
                    self.project
                )
            })?;

        let project = Project::try_from_open_project(response).with_context(|| {
            "[open_project_plm]: failed to convert raw response to intended Project structure"
        })?;

        Ok(project)
    }

    async fn process_issues_in_project(&mut self, project: &mut Project) -> anyhow::Result<()> {
        let client = self
            .client
            .clone()
            .expect("OpenProject client is not initialized");

        let project_id = project.id.clone().unwrap();
        let work_packages = client
            .work_packages(&project_id, self.batch_size)
            .await
            .with_context(|| {
                format!(
                    "[open_project_plm]: Failed to get work packages for project: {}",
                    self.project
                )
            })?;

        let mut issues = Vec::new();
        for work_package in work_packages {
            let links = &work_package["_links"];
            let mut issue = PlmIssue::try_from_open_project(work_package.clone())?;
            self.get_work_packages(links, &mut issue).await?;

            issues.push(issue)
        }

        project.issues = issues;

        Ok(())
    }
}
