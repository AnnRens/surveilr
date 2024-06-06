use std::{
    fs::{self, File},
    path::{Path, PathBuf},
};

use common::execute_sql_batch;
use pgwire::api::results::FieldInfo;
use rusqlite::{params, Connection, Result as RusqliteResult};
use serde::{Deserialize, Serialize};
use tracing::error;
use uuid::Uuid;

use crate::{
    error::{UdiPgpError, UdiPgpResult},
    Row,
};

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

    pub fn handle_ingest_rssd_id(&self, res: &serde_json::Value) -> UdiPgpResult<()> {
        //TODO: insert in uniform_resource first with this ID, then insert into the table with ulid()
        if let Some(id) = &self.config.ingest_rssd_ur_id {
            let id = if id == "RANDOM" {
                Uuid::new_v4().to_string()
            } else {
                id.to_string()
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
        }

        Ok(())
    }

    fn handle_new_table(
        &self,
        table_name: &str,
        columns: &[&str],
        rows: &[Vec<Row>],
    ) -> UdiPgpResult<()> {
        if self.config.ingest_rssd_create_table.is_some() {
            let drop_table_sql = format!("DROP TABLE IF EXISTS {}", table_name);
            self.conn.execute(&drop_table_sql, []).map_err(|err| {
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
        self.conn.execute(&create_table_sql, []).map_err(|err| {
            error!("{}", err);
            UdiPgpError::RSSDStorageError(format!(
                "Failed to create table '{}'. Err: {}",
                table_name, err
            ))
        })?;

        let placeholders = columns.iter().map(|_| "?").collect::<Vec<_>>().join(", ");
        let mut insert_sql = format!(
            "INSERT INTO {} ({}) VALUES ({})",
            table_name,
            columns.join(", "),
            placeholders
        );

        println!("=============={:#?}", self.config.replace_sql);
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
            self.conn.execute(&insert_sql, &*params).map_err(|err| {
                error!("{}", err);
                UdiPgpError::RSSDStorageError(format!(
                    "Failed to insert data into '{}'. Err: {}",
                    table_name, err
                ))
            })?;
        }

        Ok(())
    }

    pub fn write_to_rssd(
        &self,
        res: serde_json::Value,
        schema: Vec<FieldInfo>,
        rows: &[Vec<Row>],
    ) -> UdiPgpResult<()> {
        self.handle_ingest_rssd_id(&res)?;

        let columns = schema.iter().map(|s| s.name()).collect::<Vec<_>>();
        if let Some(table_name) = &self.config.ingest_rssd_create_table {
            self.handle_new_table(table_name, &columns, rows)?;
        }

        if let Some(table_name) = &self.config.ingest_rssd_create_or_append_table {
            self.handle_new_table(table_name, &columns, rows)?;
        }

        Ok(())
    }
}
