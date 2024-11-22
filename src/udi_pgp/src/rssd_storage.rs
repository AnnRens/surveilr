use pgwire::api::results::FieldInfo;
use resource_serde::{ingest::shared, persist::DbConn};
use rusqlite::params;
use serde::{Deserialize, Serialize};
use sha1::{Digest, Sha1};
use std::{
    fs::{self, File},
    path::{Path, PathBuf},
};
use tracing::error;
use uuid::Uuid;

use crate::{
    error::{UdiPgpError, UdiPgpResult},
    Row,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RSSDStorageConfig {
    #[serde(rename = "ingest-rssd-ur-id")]
    pub ingest_rssd_ur_id: Option<String>,
    #[serde(rename = "state-db-fs-path", default = "default_state_path")]
    pub state_db_fs_path: PathBuf,
    #[serde(rename = "ingest-rssd-create-table")]
    pub ingest_rssd_create_table: Option<String>,
    #[serde(rename = "ingest-rssd-create-or-append-table")]
    pub ingest_rssd_create_or_append_table: Option<String>,
    #[serde(rename = "replace-sql")]
    pub replace_sql: Option<String>,
    #[serde(rename = "alter-table")]
    pub alter_table: Option<String>,
    // this one is used by the parser
    #[serde(skip_deserializing)]
    pub sql: Option<String>,
}

fn default_state_path() -> PathBuf {
    let path = Path::new("resource-surveillance.sqlite.db");

    if !path.exists() {
        File::create(path).unwrap();
    }

    fs::canonicalize(path).unwrap()
}

impl PartialEq for RSSDStorageConfig {
    fn eq(&self, other: &Self) -> bool {
        self.ingest_rssd_ur_id == other.ingest_rssd_ur_id
            && self.state_db_fs_path == other.state_db_fs_path
            && self.ingest_rssd_create_table == other.ingest_rssd_create_table
            && self.ingest_rssd_create_or_append_table == other.ingest_rssd_create_or_append_table
            && self.replace_sql == other.replace_sql
            && self.sql == other.sql
    }
}

pub struct RSSDStorage {
    pub config: RSSDStorageConfig,
    conn: DbConn,
}

impl RSSDStorage {
    pub fn new(config: RSSDStorageConfig) -> UdiPgpResult<Self> {
        let connection = DbConn::new(&config.state_db_fs_path, 0, None).map_err(|err| {
            error!("{}", err);
            UdiPgpError::RSSDStorageError(format!(
                "[udi rssd storage]: failed to open database at: {:#?}",
                config.state_db_fs_path
            ))
        })?;

        Ok(Self {
            config,
            conn: connection,
        })
    }

    pub fn handle_ingest_rssd_id(&mut self, res: &serde_json::Value) -> UdiPgpResult<()> {
        let tx = self.conn.init(None, None).map_err(|err| {
            error!("{}", err);
            UdiPgpError::RSSDStorageError(format!(
                "[udi rssd storage]: failed to start transaction at: {:#?}",
                self.config.state_db_fs_path
            ))
        })?;

        {
            //TODO: insert in uniform_resource first with this ID, then insert into the table with ulid()
            if let Some(id) = &self.config.ingest_rssd_ur_id {
                let id = if id == "RANDOM" {
                    Uuid::new_v4().to_string()
                } else {
                    id.to_string()
                };

                let (device_id, _device_name) = shared::upsert_device(&tx, "udi rssd storage")
                    .map_err(|_e| {
                        let err = format!(
                            "[udi rssd storage] upserted_device {} in {}",
                            common::DEVICE.name,
                            self.config.state_db_fs_path.display()
                        );
                        error!(err);
                        UdiPgpError::RSSDStorageError(err)
                    })?;

                let ingest_session_id =
                    shared::create_ingest_session(&tx, &device_id, "udi rssd storage").map_err(
                        |err| {
                            error!("{}", err);
                            UdiPgpError::RSSDStorageError(err.to_string())
                        },
                    )?;

                let ur_sql = "INSERT INTO uniform_resource (uniform_resource_id, device_id, ingest_session_id, ingest_fs_path_id, uri, nature, content, content_digest, size_bytes, last_modified_at, content_fm_body_attrs, frontmatter, ingest_imap_acct_folder_id, ingest_issue_acct_project_id)
                              VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?) 
                         ON CONFLICT (device_id, content_digest, uri, size_bytes, last_modified_at) 
                           DO UPDATE SET size_bytes = EXCLUDED.size_bytes
                           RETURNING uniform_resource_id";

                let uniform_resource_id: String = tx
                    .query_row(
                        ur_sql,
                        params![
                            &id,
                            &device_id,
                            &ingest_session_id,
                            &None::<String>,
                            format!("udi_pgp://{}/", id),
                            "DQL",
                            res.to_string(),
                            {
                                let mut hasher = Sha1::new();
                                hasher.update(res.to_string().as_bytes());
                                format!("{:x}", hasher.finalize())
                            },
                            res.to_string().as_bytes().len(),
                            &None::<String>,
                            &None::<String>, // content_fm_body_attrs
                            &None::<String>, // frontmatter
                            &None::<String>, // frontmatter
                            &None::<String>, // ur_ingest_session_issue_acct_project_id
                        ],
                        |row| row.get(0),
                    )
                    .map_err(|err| {
                        error!("{}", err);
                        UdiPgpError::RSSDStorageError(err.to_string())
                    })?;

                let sql = "INSERT INTO ur_ingest_session_udi_pgp_sql (ur_ingest_session_udi_pgp_sql_id, sql, nature, content, behaviour, query_error, uniform_resource_id, ingest_session_id) VALUES (ulid(), ?1, ?2, ?3, ?4, ?5, ?6, ?7)";

                tx.execute(
                    sql,
                    params![
                        &self.config.sql,
                        "DQL",
                        res.to_string(),
                        serde_json::to_string(&self.config)?,
                        None::<String>,
                        uniform_resource_id,
                        &ingest_session_id
                    ],
                )
                .map_err(|err| {
                    error!("{}", err);
                    UdiPgpError::RSSDStorageError(format!(
                        "[udi rssd storage]: failed to write response to db. Err: {}",
                        err
                    ))
                })?;
            }
        }

        tx.commit().map_err(|err| {
            error!("{}", err);
            UdiPgpError::RSSDStorageError(String::from(
                "[udi rssd storage]: failed to commit transaction",
            ))
        })?;

        Ok(())
    }

    fn handle_new_table(
        &mut self,
        table_name: &str,
        columns: &[&str],
        rows: &[Vec<Row>],
    ) -> UdiPgpResult<()> {
        let tx = self.conn.init(None, None).map_err(|err| {
            error!("{}", err);
            UdiPgpError::RSSDStorageError(format!(
                "[udi rssd storage]: failed to start transaction at: {:#?}",
                self.config.state_db_fs_path
            ))
        })?;

        {
            if self.config.ingest_rssd_create_table.is_some() {
                let drop_table_sql = format!("DROP TABLE IF EXISTS {}", table_name);
                tx.execute(&drop_table_sql, []).map_err(|err| {
                    error!("{}", err);
                    UdiPgpError::RSSDStorageError(format!(
                        "Failed to drop existing table '{}'. Err: {}",
                        table_name, err
                    ))
                })?;
            }

            // CREATE TABLE stmt
            let columns_definition = columns
                .iter()
                .map(|&column| format!("{} TEXT", column))
                .collect::<Vec<_>>()
                .join(", ");
            let create_table_sql = format!(
                "CREATE TABLE IF NOT EXISTS {} ({})",
                table_name, columns_definition
            );
            tx.execute(&create_table_sql, []).map_err(|err| {
                error!("{}", err);
                UdiPgpError::RSSDStorageError(format!(
                    "Failed to create table '{}'. Err: {}",
                    table_name, err
                ))
            })?;

            if let Some(ref alter_sql) = self.config.alter_table {
                tx.execute(alter_sql, []).map_err(|err| {
                    error!("{}", err);
                    UdiPgpError::RSSDStorageError(format!(
                        "Failed to execute alter statement {}. Err: {}",
                        alter_sql, err
                    ))
                })?;
            }

            let placeholders = columns.iter().map(|_| "?").collect::<Vec<_>>().join(", ");
            let mut insert_sql = format!(
                "INSERT INTO {} ({}) VALUES ({})",
                table_name,
                columns.join(", "),
                placeholders
            );

            // println!("=============={:#?}", self.config.replace_sql);
            if let Some(ref replace_sql) = self.config.replace_sql {
                insert_sql.push(' ');
                insert_sql.push_str(replace_sql);
            }

            // Execute the INSERT statements for each row
            for row in rows {
                let params: Vec<&dyn rusqlite::ToSql> = row
                    .iter()
                    .map(|r| &r.value as &dyn rusqlite::ToSql)
                    .collect();
                tx.execute(&insert_sql, &*params).map_err(|err| {
                    error!("{}", err);
                    UdiPgpError::RSSDStorageError(format!(
                        "Failed to insert data into '{}'. Err: {}",
                        table_name, err
                    ))
                })?;
            }
        }

        tx.commit().map_err(|err| {
            error!("{}", err);
            UdiPgpError::RSSDStorageError(String::from(
                "[udi rssd storage]: failed to commit transaction",
            ))
        })?;

        Ok(())
    }

    pub fn write_to_rssd(
        &mut self,
        res: serde_json::Value,
        schema: Vec<FieldInfo>,
        rows: &[Vec<Row>],
    ) -> UdiPgpResult<()> {
        self.handle_ingest_rssd_id(&res)?;

        let columns = schema.iter().map(|s| s.name()).collect::<Vec<_>>();

        let create_table_opt = self.config.ingest_rssd_create_table.clone();
        let create_or_append_opt = self.config.ingest_rssd_create_or_append_table.clone();

        if let Some(table_name) = create_table_opt {
            self.handle_new_table(&table_name, &columns, rows)?;
        }

        if let Some(table_name) = create_or_append_opt {
            self.handle_new_table(&table_name, &columns, rows)?;
        }

        Ok(())
    }
}
