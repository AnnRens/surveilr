use anyhow::Context;
use async_trait::async_trait;
use indicatif::ProgressBar;

use crate::{open_project::OpenProjectBuilder, PlmIssue, Project, PLM};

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

        project.issues = work_packages
            .iter()
            .map(|issue| PlmIssue::try_from_open_project(issue.clone()))
            .collect::<anyhow::Result<Vec<_>>>()?;

        Ok(())
    }
}
