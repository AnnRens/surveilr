use async_trait::async_trait;
use indicatif::ProgressBar;
use jira_query::JiraInstance;

use crate::{Project, PLM};

impl From<jira_query::Project> for Project {
    fn from(value: jira_query::Project) -> Self {
        Project {
            name: value.name,
            description: None,
            issues: vec![],
            metadata: value.extra,
        }
    }
}

pub struct JiraPLM {
    pub instance: Option<JiraInstance>,
    pub host: String,
    pub api_key: Option<String>,
    pub project: Option<String>,
    pub batch_size: u64,
    pub progress: Option<ProgressBar>,
}

impl JiraPLM {
    pub fn new(host: &str, api_key: Option<String>) -> Self {
        JiraPLM {
            instance: None,
            host: host.to_string(),
            api_key,
            project: None,
            batch_size: 0,
            progress: None,
        }
    }

    pub fn batch_size(&mut self, batch: u64) -> &mut Self {
        self.batch_size = batch;
        self
    }

    pub fn with_project(&mut self, project: &str) -> &mut Self {
        self.project = Some(project.to_string());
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
        todo!()
    }

    fn progress(&mut self) -> bool {
        self.progress.is_some()
    }

    async fn project_details(&mut self) -> anyhow::Result<Project> {
        todo!()
    }

    async fn process_issues_in_project(&mut self, _project: &mut Project) -> anyhow::Result<()> {
        todo!()
    }
}
