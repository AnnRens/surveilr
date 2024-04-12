use anyhow::Context;
use resource_issues::{GithubIssueProvider, ResourceIssueProvider};
use rusqlite::params;
use sha1::{Digest, Sha1};

use crate::{
    cmd::issues::{IngestIssuesArgs, IssueProviders},
    ingest::{shared, IngestContext},
};

pub async fn ingest_issues(args: &IngestIssuesArgs) -> anyhow::Result<()> {
    let mut dbc = shared::establish_db_connection(&args.state_db_fs_path, "issues")?;
    let db_fs_path = &dbc.db_fs_path.clone();

    let tx = shared::start_transaction(&mut dbc, &args.state_db_init_sql, "issues")?;
    let (device_id, _) = shared::upsert_device(&tx, "issues")?;
    let ingest_session_id = shared::create_ingest_session(&tx, &device_id, "issues")?;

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

    {
        let mut ingest_stmts = IngestContext::from_conn(&tx, db_fs_path)
            .with_context(|| format!("[ingest_issues] ingest_stmts in {}", db_fs_path))?;

        let acct_id: String = ingest_stmts
            .ur_ingest_session_issue_account_stmt
            .query_row(
                params![
                    &ingest_session_id,
                    provider.provider_name(),
                    provider.org_name(),
                ],
                |row| row.get(0),
            )?;

        let mut project = provider.project_details().await?;
        let project_id: String = {
            ingest_stmts
                .ur_ingest_session_issue_acct_project_stmt
                .query_row(
                    params![
                        &ingest_session_id,
                        acct_id,
                        None::<String>,
                        project.name,
                        project.description,
                        serde_json::to_string_pretty(&project.metadata)?
                    ],
                    |row| row.get(0),
                )?
        };

        provider.process_issues_in_project(&mut project).await?;
        // println!("{project:#?}");

        for issue in project.issues {
            let ur_id: String = {
                ingest_stmts.ins_ur_stmt.query_row(
                    params![
                        device_id,
                        ingest_session_id,
                        &None::<String>,
                        issue.url,
                        "json".to_string(),
                        issue.raw_issue,
                        {
                            let mut hasher = Sha1::new();
                            hasher.update(issue.raw_issue.as_bytes());
                            format!("{:x}", hasher.finalize())
                        },
                        issue.raw_issue.as_bytes().len(),
                        issue.updated_at,
                        &None::<String>, // content_fm_body_attrs
                        &None::<String>, // frontmatter
                        &None::<String>,
                        project_id
                    ],
                    |row| row.get(0),
                )?
            };

            let _ticket_id: String = {
                ingest_stmts
                    .ur_ingest_session_issue_acct_project_ticket_stmt
                    .query_row(
                        params![
                            ingest_session_id,
                            project_id,
                            ur_id,
                            issue.issue_id,
                            None::<String>,
                            issue.title,
                            issue.body,
                            issue.state,
                            serde_json::to_string_pretty(&issue.assigned_to)?,
                            issue.url,
                            serde_json::to_string_pretty(&issue.user)?,
                            issue.closed_at,
                            issue.created_at,
                            issue.updated_at,
                        ],
                        |row| row.get(0),
                    )?
            };
        }

        // let start = Instant::now();

        // let email_ingest_duration = format!("{:.2?}", start.elapsed());
    }

    shared::finalize_transaction(tx, "issues")
}
