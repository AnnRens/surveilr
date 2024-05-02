use anyhow::Context;
use resource_plm::{elaboration::PlmElaboration, GithubPLM, JiraPLM, PLM};
use rusqlite::params;

mod resources_insert;

use crate::{
    cmd::issues::{IngestIssuesArgs, IssueProviders},
    ingest::{shared, IngestContext},
};

use super::shared::{InsertableResource, ResourceElaboration, ResourceElaborationType};

pub async fn ingest_plm(args: &IngestIssuesArgs) -> anyhow::Result<()> {
    let mut dbc = shared::establish_db_connection(&args.state_db_fs_path, "issues")?;
    let db_fs_path = &dbc.db_fs_path.clone();

    let tx = shared::start_transaction(&mut dbc, &args.state_db_init_sql, "issues")?;
    let (device_id, _) = shared::upsert_device(&tx, "issues")?;
    let ingest_session_id = shared::create_ingest_session(&tx, &device_id, "issues")?;

    let mut plm: Box<dyn PLM> = match &args.command {
        IssueProviders::Github(iga) => {
            let mut github_provider = GithubPLM::new(&iga.org, &iga.repo, iga.token.clone());
            github_provider.batch_size(args.batch_size);
            Box::new(github_provider)
        }
        IssueProviders::Jira(ja) => {
            let mut jira_config = JiraPLM::new(&ja.org, ja.key.clone(), &ja.project);
            jira_config.batch_size(args.batch_size);
            Box::new(jira_config)
        }
    };

    plm.init()
        .await
        .with_context(|| "Failed to initialize PLM")?;

    {
        let mut ingest_stmts = IngestContext::from_conn(&tx, db_fs_path)
            .with_context(|| format!("[ingest_issues] ingest_stmts in {}", db_fs_path))?;

        let acct_id: String = ingest_stmts.ur_ingest_session_plm_account_stmt.query_row(
            params![&ingest_session_id, plm.product_name(), plm.org_name(),],
            |row| row.get(0),
        )?;

        let mut elaboration = ResourceElaboration {
            resource_type: ResourceElaborationType::Plm,
            elaboration: PlmElaboration {
                config: serde_json::Value::Null,
            },
            device_id,
            ingest_session_id,
            progress: plm.progress(),
            extract_attachment_method: resource::AttachmentExtraction::Skip,
        };
        let mut project = plm.project_details().await?;
        let inserted_project_id = project.insert(
            &mut ingest_stmts,
            Some((acct_id.clone(), "".to_string(), "".to_string())),
            &mut elaboration,
        )?;

        plm.process_issues_in_project(&mut project).await?;
        // println!("{project:#?}");

        for issue in project.issues {
            issue.insert(
                &mut ingest_stmts,
                Some((inserted_project_id.clone(), "".to_string(), "".to_string())),
                &mut elaboration,
            )?;
        }
    }

    shared::finalize_transaction(tx, "issues")
}
