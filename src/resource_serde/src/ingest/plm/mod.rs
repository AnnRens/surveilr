use anyhow::Context;
use resource::AttachmentExtraction;
use resource_plm::{elaboration::PlmElaboration, GithubPLM, GitlabPLM, JiraPLM, PLM};
use rusqlite::params;
use tracing::{info, warn};
use tokio::time::{sleep, Duration};
use cron::Schedule;
use std::str::FromStr;

mod resources_insert;
use crate::{
    cmd::{
        imap::ExtractAttachment,
        plm::{IngestPlmArgs, PLMProviders},
    },
    ingest::{shared, IngestContext},
    script::Script,
};
use resource_plm::OpenProjectPLM;

use super::shared::{InsertableResource, ResourceElaboration, ResourceElaborationType};

pub async fn ingest_plm(args: &IngestPlmArgs, lifecycle_sql: Option<Script>) -> anyhow::Result<()> {
    // Check if watch mode is enabled
    if args.watch {
        return start_plm_watch_mode(args, lifecycle_sql).await;
    }
    
    // Call the core ingestion logic
    ingest_plm_core(args, lifecycle_sql).await
}

/// Start PLM watch mode with cron-based scheduling
async fn start_plm_watch_mode(args: &IngestPlmArgs, lifecycle_sql: Option<Script>) -> anyhow::Result<()> {
    info!("Starting PLM watch mode with interval: {}", args.watch_interval);
    
    // Parse the cron expression
    let schedule = Schedule::from_str(&args.watch_interval)
        .with_context(|| format!("Invalid cron expression: {}", args.watch_interval))?;
    
    info!("PLM daemon mode started. Press Ctrl+C to stop.");
    
    // Perform initial ingestion immediately
    info!("Starting initial PLM ingestion...");
    match ingest_plm_core(args, lifecycle_sql.clone()).await {
        Ok(_) => {
            info!("Initial PLM ingestion completed successfully");
        }
        Err(e) => {
            warn!("Initial PLM ingestion failed: {}", e);
        }
    }
    
    loop {
        // Calculate next execution time
        let now = chrono::Utc::now();
        let next_run = schedule.upcoming(chrono::Utc).next();
        
        if let Some(next_time) = next_run {
            let duration_until_next = (next_time - now).to_std().unwrap_or(Duration::from_secs(60));
            
            info!("Next PLM check scheduled for: {}", next_time.format("%Y-%m-%d %H:%M:%S UTC"));
            
            // Wait until next scheduled time
            sleep(duration_until_next).await;
            
            // Execute PLM ingestion
            info!("Starting scheduled PLM ingestion...");
            match ingest_plm_core(args, lifecycle_sql.clone()).await {
                Ok(_) => {
                    info!("PLM ingestion completed successfully");
                }
                Err(e) => {
                    warn!("PLM ingestion failed: {}", e);
                }
            }
        } else {
            warn!("No future execution time found for cron expression: {}", args.watch_interval);
            sleep(Duration::from_secs(60)).await;
        }
    }
}

/// Core PLM ingestion logic extracted from the main function
async fn ingest_plm_core(args: &IngestPlmArgs, lifecycle_sql: Option<Script>) -> anyhow::Result<()> {
    let mut dbc = shared::establish_db_connection(&args.state_db_fs_path, "issues")?;
    let db_fs_path = &dbc.db_fs_path.clone();

    let tx = shared::start_transaction(&mut dbc, &args.state_db_init_sql, "issues", lifecycle_sql)?;
    let (device_id, _) = shared::upsert_device(&tx, "issues")?;
    let ingest_session_id = shared::create_ingest_session(&tx, &device_id, "issues")?;

    let mut plm: Box<dyn PLM> = match &args.command {
        PLMProviders::Github(iga) => {
            let mut github_provider = GithubPLM::new(
                &iga.org,
                &iga.repo,
                iga.token.clone(),
                iga.state.clone().unwrap_or_default().to_string().as_str(),
            );
            github_provider.batch_size(args.batch_size);
            if args.progress {
                github_provider.with_progress();
            }
            Box::new(github_provider)
        }
        PLMProviders::Jira(ja) => {
            let mut jira_config =
                JiraPLM::new(&ja.org, ja.key.clone(), &ja.project, ja.user.clone());
            jira_config.batch_size(args.batch_size);
            if args.progress {
                jira_config.with_progress();
            }
            Box::new(jira_config)
        }
        PLMProviders::Gitlab(gla) => {
            let mut gitlab_provider =
                GitlabPLM::new(&gla.host, &gla.organization, &gla.project, &gla.token);

            gitlab_provider
                .with_state(gla.state.clone().unwrap_or_default().to_string().as_str())
                .with_batch_size(args.batch_size);

            Box::new(gitlab_provider)
        }
        PLMProviders::OpenProject(opa) => {
            let provider = OpenProjectPLM {
                client: None,
                host: opa.host.to_string(),
                token: opa.token.to_string(),
                project: opa.project.to_string(),
                batch_size: args.batch_size,
                progress: None,
            };
            Box::new(provider)
        }
    };

    plm.init()
        .await
        .with_context(|| "Failed to initialize PLM")?;

    {
        let mut ingest_stmts = IngestContext::from_conn(&tx, db_fs_path)
            .with_context(|| format!("[ingest_issues] ingest_stmts in {db_fs_path}"))?;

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
            extract_attachment_method: {
                if let Some(method) = &args.extract_attachments {
                    match method {
                        ExtractAttachment::No => AttachmentExtraction::Skip,
                        ExtractAttachment::UniformResource => AttachmentExtraction::UniformResource,
                        ExtractAttachment::Yes => AttachmentExtraction::AttachmentTable,
                    }
                } else {
                    AttachmentExtraction::Skip
                }
            },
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
