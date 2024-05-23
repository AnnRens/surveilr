use crate::{Project, PLM};
use async_trait::async_trait;
use gitlab::{api::issues::IssueState, Gitlab};
use indicatif::ProgressBar;

#[derive(Debug, Clone)]
pub struct GitlabPLM {
    pub client: Option<Gitlab>,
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
        todo!()
    }

    async fn project_details(&mut self) -> anyhow::Result<Project> {
        todo!()
    }

    async fn process_issues_in_project(&mut self, project: &mut Project) -> anyhow::Result<()> {
        todo!()
    }
}
