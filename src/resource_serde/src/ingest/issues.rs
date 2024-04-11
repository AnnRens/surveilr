use crate::cmd::issues::IngestIssuesArgs;

pub async fn ingest_issues(args: &IngestIssuesArgs) -> anyhow::Result<()> {
    let config = args.clone().into();
    resource_issues::provide(&config).await?;
    Ok(())
}
