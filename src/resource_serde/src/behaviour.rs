use anyhow::{anyhow, Context};
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{cmd::IngestFilesArgs, ingest::IngestFilesBehavior};

#[derive(Serialize, Deserialize)]
pub struct SurveilrCliWrapper {
    #[serde(rename = "surveilr-cli")]
    pub surveilr_cli: Behaviour,
}

#[derive(Serialize, Deserialize, Default, Clone)]
pub struct IngestImapBehaviour;

#[derive(Serialize, Deserialize, Default, Clone)]
pub struct IngestPlmBehaviour;

#[derive(Serialize, Deserialize, Default, Clone)]
pub struct ShellBehaviour;

#[derive(Serialize, Deserialize, Default, Clone)]
pub struct IngestionBehaviour {
    files: IngestFilesBehavior,
    imap: IngestImapBehaviour,
    plm: IngestPlmBehaviour,
}

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct Behaviour {
    pub ingest: IngestionBehaviour,
    pub shell: ShellBehaviour,
    pub osquery_ms: OsqueryMsBehavior
}

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct OsqueryMsBehavior {
    /// regex value that'll match all notebook names like that
    pub code_notebook_name: Option<String>,
    pub policy_notebook_name: Option<String>,
    pub result_filters_notebook_name: Option<String>,
    pub query: Option<Value>
}

impl Behaviour {
    pub fn new() -> Self {
        Behaviour {
            ingest: IngestionBehaviour::default(),
            shell: ShellBehaviour,
            osquery_ms: Default::default()
        }
    }

    pub fn from_json(json_text: &str) -> anyhow::Result<Self> {
        serde_json::from_str(json_text).map_err(|err| anyhow!("{err}"))
    }

    pub fn from_surveilr_cli_json(json_text: &str) -> anyhow::Result<SurveilrCliWrapper> {
        serde_json::from_str(json_text).map_err(|err| anyhow!("{err}"))
    }

    pub fn persistable_json_text(&self) -> anyhow::Result<String> {
        let wrapper = SurveilrCliWrapper {
            surveilr_cli: self.clone(),
        };
        serde_json::to_string_pretty(&wrapper).map_err(|err| anyhow!("{err}"))
    }

    pub fn get_behaviour_with_name(
        conn: &Connection,
        device_id: &str,
        behavior_name: &str,
    ) -> anyhow::Result<(String, String)> {
        let (behavior_id, behavior_json): (String, String) = conn
        .query_row(
            r#"
           SELECT behavior_id, behavior_conf_json 
             FROM behavior 
            WHERE device_id = ?1 AND behavior_name = ?2 
         ORDER BY created_at desc 
            LIMIT 1"#,
            params![device_id, behavior_name],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .with_context(|| {
            format!(
                "[Behaviour.with_file_ingestion_behaviour] unable to read behavior '{behavior_name}' from behavior table"
            )
        })?;
        Ok((behavior_id, behavior_json))
    }

    pub fn with_file_ingestion_behaviour(
        &mut self,
        device_id: &str,
        ingest_args: &IngestFilesArgs,
        conn: &Connection,
    ) -> anyhow::Result<(IngestFilesBehavior, Option<String>)> {
        let (files_bahaviour, behaviour_id) = {
            if let Some(behavior_name) = &ingest_args.behavior {
                let (behavior_id, behavior_json): (String, String) =
                    Self::get_behaviour_with_name(conn, device_id, behavior_name)?;
                let behavior = Self::from_surveilr_cli_json(&behavior_json)
                    .map(|wrapper| wrapper.surveilr_cli)
                    .or_else(|_| Behaviour::from_json(&behavior_json))
                    .with_context(|| {
                        format!(
                            "[Behaviour.with_file_ingestion_behaviour] unable to deserialize behavior {} in {}",
                            behavior_json, ingest_args.state_db_fs_path
                        )
                    })?;
                (behavior.ingest.files, Some(behavior_id))
            } else {
                (
                    IngestFilesBehavior::from_ingest_args(ingest_args, conn)?,
                    None,
                )
            }
        };

        self.ingest.files = files_bahaviour.clone();
        Ok((files_bahaviour, behaviour_id))
    }

    pub fn save(
        &self,
        conn: &Connection,
        device_id: &String,
        behavior_name: &String,
    ) -> anyhow::Result<String> {
        let behavior_id: String = conn
            .query_row(
                r#"
             INSERT INTO behavior (behavior_id, device_id, behavior_name, behavior_conf_json)
                           VALUES (ulid(), ?, ?, ?)
             ON CONFLICT (device_id, behavior_name) DO UPDATE
                     SET behavior_conf_json = EXCLUDED.behavior_conf_json, 
                         updated_at = CURRENT_TIMESTAMP
               RETURNING behavior_id"#,
                params![device_id, behavior_name, self.persistable_json_text()?],
                |row| row.get(0),
            )
            .with_context(|| {
                format!(
                    "[Behaviour.save] unable to save behavior '{behavior_name}'"
                )
            })?;
        Ok(behavior_id)
    }
}
