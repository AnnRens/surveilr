use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RSSDStorageConfig {
    #[serde(rename = "ingest-rssd-ur-id")]
    pub ingest_rssd_ur_id: Option<String>,
    #[serde(rename = "state-db-fs-path")]
    pub state_db_fs_path: Option<String>,
    #[serde(rename = "ingest-rssd-create-table")]
    pub ingest_rssd_create_table: Option<String>,
    #[serde(rename = "ingest-rssd-create-or-append-table")]
    pub ingest_rssd_create_or_append_table: Option<String>,
    #[serde(rename = "replace-sql")]
    pub replace_sql: Option<String>,
    // this one is used by the parser
    pub sql: Option<String>,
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
