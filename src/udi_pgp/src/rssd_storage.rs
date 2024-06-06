use std::{
    fs::{self, File},
    path::{Path, PathBuf},
};

use common::execute_sql_batch;
use rusqlite::{params, Connection, Result as RusqliteResult};
use serde::{Deserialize, Serialize};
use tracing::error;
use uuid::Uuid;

use crate::error::{UdiPgpError, UdiPgpResult};

const INGEST_UDI_PGP_SQL_DDL: &str = r#"
CREATE TABLE IF NOT EXISTS "ur_ingest_session_udi_pgp_sql" (
    "ur_ingest_session_udi_pgp_sql_id" VARCHAR PRIMARY KEY NOT NULL,
    "sql" TEXT NOT NULL,
    "nature" TEXT NOT NULL,
    "content" BLOB,
    "behaviour" TEXT CHECK(json_valid(behaviour) OR behaviour IS NULL),
    "query_error" TEXT,
    "uniform_resource_id" VARCHAR,
    "ingest_session_id" VARCHAR,
    "created_at" TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
    "created_by" TEXT DEFAULT 'UNKNOWN',
    "updated_at" TIMESTAMPTZ,
    "updated_by" TEXT,
    "deleted_at" TIMESTAMPTZ,
    "deleted_by" TEXT,
    "activity_log" TEXT,
    FOREIGN KEY("uniform_resource_id") REFERENCES "uniform_resource"("uniform_resource_id"),
    FOREIGN KEY("ingest_session_id") REFERENCES "ur_ingest_session"("ur_ingest_session_id"),
    UNIQUE("sql", "ingest_session_id")
);
"#;

execute_sql_batch!(udi_ingest_sql_ddl, INGEST_UDI_PGP_SQL_DDL);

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
    conn: Connection,
}

impl RSSDStorage {
    pub fn new(config: RSSDStorageConfig) -> UdiPgpResult<Self> {
        let connection = Connection::open(&config.state_db_fs_path).map_err(|err| {
            error!("{}", err);
            UdiPgpError::RSSDStorageError(format!(
                "[udi rssd storage]: failed to open database at: {:#?}",
                config.state_db_fs_path
            ))
        })?;

        udi_ingest_sql_ddl(&connection).map_err(|err| {
            UdiPgpError::RSSDStorageError(format!(
                "Failed to execute DDL statement againts RSSD: {:#?}. Err: {}",
                config.state_db_fs_path, err
            ))
        })?;

        Ok(Self {
            config,
            conn: connection,
        })
    }

    pub fn write_to_rssd(&self, res: serde_json::Value) -> UdiPgpResult<()> {
        let id = match &self.config.ingest_rssd_ur_id {
            None => Uuid::new_v4().to_string(),
            Some(id) => {
                if id.as_str() == "RANDOM" {
                    Uuid::new_v4().to_string()
                } else {
                    id.to_string()
                }
            }
        };

        let sql = "INSERT INTO ur_ingest_session_udi_pgp_sql (ur_ingest_session_udi_pgp_sql_id, sql, nature, content, behaviour, query_error, uniform_resource_id, ingest_session_id) VALUES (?1, ?2, ?3, ?4, ?5, ?6, NULL, NULL)";

        let conn = &self.conn;
        conn.execute(
            sql,
            params![
                id,
                &self.config.sql,
                "DQL",
                res.to_string(),
                serde_json::to_string(&self.config)?,
                None::<String>
            ],
        )
        .map_err(|err| {
            error!("{}", err);
            UdiPgpError::RSSDStorageError(format!(
                "[udi rssd storage]: failed to write response to db. Err: {}",
                err
            ))
        })?;

        Ok(())
    }
}
