use anyhow::Context;
use resource_issues::{GithubIssueProvider, ResourceIssueProvider};

use crate::cmd::issues::{IngestIssuesArgs, IssueProviders};

pub async fn ingest_issues(args: &IngestIssuesArgs) -> anyhow::Result<()> {
    let mut provider: Box<dyn ResourceIssueProvider> = match &args.command {
        IssueProviders::Github(iga) => {
            let mut github_provider =
                GithubIssueProvider::new(&iga.org, &iga.repo, iga.token.clone());
            github_provider.batch_size(args.batch_size);
            Box::new(github_provider)
        }
    };

    provider
        .init()
        .await
        .with_context(|| "Failed to initialize provider")?;
    let mut project = provider.project_details().await?;
    provider.process_issues_in_project(&mut project).await?;

    println!("{project:#?}");

    Ok(())
}
