use std::collections::HashSet;

use anyhow::anyhow;
use common::DEVICE;
use distributed::create_scheduled_distributed_query;
use jaq_core::{
    load::{Arena, File, Loader},
    Ctx, RcIter,
};
use jaq_json::Val;
use resource_serde::{
    behaviour::{Behaviour, OsqueryMsBehavior},
    ingest::{INS_UR_INGEST_SESSION_SQL, INS_UR_SQL},
    persist::upserted_device,
};
use rusqlite::{params, Error, OptionalExtension, Transaction};
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use sha1::{Digest, Sha1};
use uuid::Uuid;

use crate::{
    ConfigResponse, EnrollRequest, EnrollResponse, FileCarvingGovernance, LogRequest, LogResponse,
    BEHAVIOUR_CONFIG_SELECT_SQL, OSQUERY_MS_LOG_INSERT_SQL, OSQUERY_MS_NODE_INSERT_SQL,
};

pub mod carve;
pub mod distributed;

pub struct EnrollNodeRequestConfig {
    pub behaviour_name: Option<String>,
    pub notebook_name: Option<String>,
    pub result_filters_notebook_name: Option<String>,
    pub policy_notebook_name: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CellGovernancePolicy {
    required_note: String,
    resolution: String,
    critical: bool,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CellGovernance {
    #[serde(rename = "osquery-ms-interval")]
    pub osquery_ms_interval: i64,
    targets: Vec<String>,
    #[serde(rename = "results-uniform-resource-store-jq-filters")]
    pub res_ur_jq_filters: Vec<String>,
    pub singleton: bool,
    pub policy: Option<CellGovernancePolicy>,
}

struct FilteredData {
    log: Value,
    singleton: bool,
    cell_id: String,
    query: String,
}

const OSQUERY_MS_FILE_CARVE: &str = "osQuery MS File Carve";
fn check_for_file_carving_notebooks(
    tx: &Transaction,
    node_key: &str,
    platform: &str,
) -> rusqlite::Result<()> {
    let sql = format!(
        "SELECT 
            code_notebook_cell_id,
            cell_name, 
            cell_governance 
        FROM 
            code_notebook_cell 
        WHERE 
            notebook_name = '{OSQUERY_MS_FILE_CARVE}'"
    );

    let mut stmt = tx.prepare(&sql)?;

    let rows = stmt.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?, // code_notebook_cell_id
            row.get::<_, String>(1)?, // cell_name (path to carve)
            row.get::<_, String>(2)?, // cell_governance (JSON)
        ))
    })?;

    for row_result in rows {
        let (cell_id, path, governance_json) = row_result?;

        let governance: FileCarvingGovernance = match serde_json::from_str(&governance_json) {
            Ok(gov) => gov,
            Err(e) => {
                eprintln!("Error parsing cell governance: {}", e);
                continue;
            }
        };

        let platform_lower = platform.to_lowercase();
        if !governance
            .targets
            .iter()
            .any(|t| t.to_lowercase() == platform_lower)
        {
            continue;
        }

        let query_sql = format!("SELECT * FROM carves WHERE path = '{}' AND carve = 1", path);
        let query_name = format!(
            "notebook_carve_{}",
            Uuid::new_v4().to_string().replace("-", "")
        );

        let query_metadata = json!({
            "source": "notebook",
            "notebook_cell_id": cell_id,
            "path": path,
            "interval": governance.interval,
            "post_process": governance.post_process_carved,
            "persist_as_ur": governance.persist_carved_as_ur.unwrap_or(true)
        });

        match create_scheduled_distributed_query(
            tx,
            node_key,
            &query_name,
            &query_sql,
            None,
            governance.interval as i64,
            &query_metadata.to_string(),
        ) {
            Ok(query_id) => {
                println!(
                    "Created notebook-based carve query for path {} on node {} (interval: {}s, query_id: {})",
                    path, node_key, governance.interval, query_id
                );
            }
            Err(e) => {
                eprintln!("Failed to create carve query for path {}: {}", path, e);
            }
        }
    }

    Ok(())
}

pub fn enroll_node(
    tx: &Transaction,
    payload: &EnrollRequest,
    enroll_secret: &str,
    req_config: EnrollNodeRequestConfig,
) -> rusqlite::Result<EnrollResponse> {
    if payload.enroll_secret != enroll_secret {
        return Err(Error::ModuleError(format!(
            "Failed verification with secret key, got: {}",
            payload.enroll_secret
        )));
    }

    let (device_id, _) = upserted_device(tx, &DEVICE)?;
    let EnrollNodeRequestConfig {
        behaviour_name,
        notebook_name,
        result_filters_notebook_name,
        policy_notebook_name,
    } = req_config;

    let behavior_id = match behaviour_name {
        Some(name) => {
            let (id, _) = Behaviour::get_behaviour_with_name(tx, &device_id, &name)
                .map_err(|err| rusqlite::Error::UserFunctionError(err.into()))?;

            id
        }
        None => {
            let code_notebook_name =
                notebook_name.or(Some(String::from("osQuery Management Server (Prime)")));
            let policy_notebook_name =
                policy_notebook_name.or(Some(String::from("osQuery Management Server (Policy)")));

            let behaviour = Behaviour {
                osquery_ms: OsqueryMsBehavior {
                    code_notebook_name,
                    query: None,
                    result_filters_notebook_name,
                    policy_notebook_name,
                },
                ..Default::default()
            };

            behaviour
                .save(
                    tx,
                    &device_id,
                    &format!("osquery-ms-{}", payload.host_identifier),
                )
                .map_err(|err| rusqlite::Error::UserFunctionError(err.into()))?
        }
    };

    let target = payload
        .host_details
        .osquery_info
        .as_ref()
        .map(|os| os.build_platform.clone())
        .unwrap_or_default();

    let node_key: String = tx.query_row(
        OSQUERY_MS_NODE_INSERT_SQL,
        params![
            payload.host_identifier,
            payload
                .host_details
                .os_version
                .as_ref()
                .map(|os| os.version.clone())
                .unwrap_or_default(),
            payload
                .host_details
                .os_version
                .as_ref()
                .map(|os| os.platform.clone())
                .unwrap_or_default(),
            device_id,
            behavior_id,
            payload
                .host_details
                .osquery_info
                .as_ref()
                .map(|os| os.version.clone())
                .unwrap_or_default(),
            &target,
        ],
        |row| row.get(0),
    )?;

    check_for_file_carving_notebooks(tx, &node_key, &target)?;

    Ok(EnrollResponse {
        node_key: Some(node_key),
        node_invalid: false,
    })
}

fn update_node_last_seen(tx: &Transaction, node_key: &str) -> rusqlite::Result<()> {
    let _ = tx.execute("UPDATE surveilr_osquery_ms_node SET last_seen = CURRENT_TIMESTAMP, updated_at = CURRENT_TIMESTAMP WHERE node_key = ?", params![node_key])?;
    Ok(())
}

pub fn post_results_filtering(input: &Value, code: &str) -> anyhow::Result<Value> {
    let program = File { code, path: () };
    let loader = Loader::new(jaq_std::defs().chain(jaq_json::defs()));
    let arena = Arena::default();

    let modules = loader
        .load(&arena, program)
        .map_err(|e| anyhow!("Failed to load JAQ program: {:#?}", e))?;

    let filter = jaq_core::Compiler::default()
        .with_funs(jaq_std::funs().chain(jaq_json::funs()))
        .compile(modules)
        .map_err(|e| anyhow::anyhow!("Failed to compile JAQ filter: {:#?}", e))?;

    let inputs = RcIter::new(core::iter::empty());

    let output: Vec<Val> = filter
        .run((Ctx::new([], &inputs), Val::from(input.clone())))
        .map(|res| res.map_err(|e| anyhow!("Failed to evaluate JAQ filter: {}", e)))
        .collect::<anyhow::Result<Vec<_>>>()?;

    output
        .first()
        .map(|val| val.clone().into())
        .ok_or_else(|| anyhow::anyhow!("JAQ filter produced no output"))
}

fn retrieve_queries_from_notebooks(
    tx: &Transaction,
    notebook_name: &str,
    queries: &mut Map<String, Value>,
    node_platform: Option<&String>,
) -> Result<(), rusqlite::Error> {
    let like_pattern = format!("%{}%", notebook_name);

    let mut stmt = tx.prepare(
                    "SELECT cell_name, interpretable_code, cell_governance FROM code_notebook_cell WHERE notebook_name LIKE?1",
                )?;
    let rows = stmt.query_map(params![like_pattern], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
        ))
    })?;

    for row in rows {
        let (cell_name, interpretable_code, cell_gov) = row?;

        let cell_governance: CellGovernance = serde_json::from_str(&cell_gov)
            .map_err(|err| rusqlite::Error::UserFunctionError(err.into()))?;

        if let Some(platform) = node_platform {
            if !cell_governance.targets.contains(&platform.to_lowercase()) {
                continue;
            }
        }

        let interval = cell_governance.osquery_ms_interval;

        let cell_json = json!({
            "query": interpretable_code,
            "interval": interval
        });

        queries.insert(cell_name, cell_json);
    }
    Ok(())
}

pub fn fetch_config(tx: &Transaction, node_key: &str) -> Result<ConfigResponse, rusqlite::Error> {
    update_node_last_seen(tx, node_key)?;

    let (behavior_id, node_platform): (String, String) = tx.query_row(
        "SELECT behavior_id, osquery_build_platform FROM surveilr_osquery_ms_node WHERE node_key = ?",
        params![node_key],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;

    let config_json: Value = tx
        .query_row(BEHAVIOUR_CONFIG_SELECT_SQL, params![behavior_id], |row| {
            let config_str: String = row.get(0)?;
            let full_behaviour = Behaviour::from_surveilr_cli_json(&config_str)
                .map_err(|err| rusqlite::Error::UserFunctionError(err.into()))?;

            let mut merged_json = serde_json::Map::new();

            if let Some(notebook_name) = full_behaviour.surveilr_cli.osquery_ms.code_notebook_name {
                retrieve_queries_from_notebooks(
                    tx,
                    &notebook_name,
                    &mut merged_json,
                    Some(&node_platform),
                )?;
            }

            if let Some(notebook_name) = full_behaviour.surveilr_cli.osquery_ms.policy_notebook_name
            {
                retrieve_queries_from_notebooks(
                    tx,
                    &notebook_name,
                    &mut merged_json,
                    Some(&node_platform),
                )?;
            }

            if let Some(json) = full_behaviour.surveilr_cli.osquery_ms.query {
                if let Some(map) = json.as_object() {
                    merged_json.extend(map.clone());
                }
            }

            Ok(serde_json::Value::Object(merged_json))
        })
        .optional()?
        .unwrap_or_else(|| serde_json::json!({}));

    Ok(ConfigResponse {
        node_invalid: config_json.is_null(),
        schedule: config_json,
    })
}

pub fn process_log(
    tx: Transaction,
    payload: &LogRequest,
    keep_status_logs: bool,
    persist_raw_logs: bool,
) -> rusqlite::Result<LogResponse> {
    update_node_last_seen(&tx, &payload.node_key)?;

    if payload.log_type == "status" {
        if keep_status_logs {
            add_log(&tx, payload, &vec![])?;
            tx.commit()?;
        }
        return Ok(LogResponse {
            node_invalid: false,
        });
    }

    if payload.log_type == "result" {
        let (behavior_conf_json, device_id, behavior_id) =
            get_behaviour_and_device_id(&payload.node_key, &tx)?;

        let ingest_session_id = start_session(&tx, &behavior_id, &device_id, &behavior_conf_json)?;
        let data = payload.data.as_array().unwrap();
        // println!("{data:#?}");

        let mut filtered_data = Vec::new();
        let mut applied_filters = HashSet::new();

        for entry in data {
            let log_name = entry["name"].as_str().unwrap();

            let mut data = entry.clone();

            let (raw_cell_gov, cell_id, interpretable_code): (String, String, String) = tx.query_row(
                "SELECT cell_governance, code_notebook_cell_id, interpretable_code FROM code_notebook_cell WHERE cell_name = ?1",
                params![&log_name],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )?;

            let cell_governance: CellGovernance = {
                serde_json::from_str(&raw_cell_gov)
                    .map_err(|err| rusqlite::Error::UserFunctionError(err.into()))?
            };

            cell_governance
                .res_ur_jq_filters
                .iter()
                .for_each(|program| {
                    if let Ok(res) = post_results_filtering(&data, program) {
                        applied_filters.insert(program.clone());
                        data = res;
                    }
                });

            filtered_data.push(FilteredData {
                log: data,
                singleton: cell_governance.singleton,
                query: interpretable_code,
                cell_id,
            });
        }

        if persist_raw_logs {
            let logs = filtered_data
                .iter()
                .map(|d| d.log.clone())
                .collect::<Vec<_>>();
            let logs = serde_json::to_string(&logs).unwrap();

            let _: String = tx.query_row(
                OSQUERY_MS_LOG_INSERT_SQL,
                params![
                    payload.node_key,
                    payload.log_type,
                    &logs,
                    serde_json::to_string(&applied_filters).unwrap()
                ],
                |row| row.get(0),
            )?;
        }

        for entry in &mut filtered_data {
            let FilteredData {
                log,
                singleton,
                cell_id,
                query,
            } = entry;

            log["surveilrOsQueryMsNodeKey"] = Value::String(payload.node_key.clone());
            log["query"] = Value::String(query.to_string());
            log["surveilrCodeNotebookId"] = Value::String(cell_id.to_string());

            if *singleton {
                let log_name = log["name"].as_str().unwrap();
                let existing_ur_id: Option<String> = tx
                    .query_row(
                        "SELECT 
                                ur.uniform_resource_id
                            FROM 
                                uniform_resource AS ur
                            WHERE 
                                ur.uri = 'osquery-ms:query-result'
                                AND json_extract(ur.content, '$.surveilrOsQueryMsNodeKey') = ?1
                                AND json_extract(ur.content, '$.name') = ?2
                                AND json_extract(ur.content, '$.query') = ?3;",
                        params![&payload.node_key, log_name, query.clone()],
                        |row| row.get(0),
                    )
                    .optional()?;

                match existing_ur_id {
                    Some(ur_id) => {
                        tx.execute(
                            "UPDATE uniform_resource
                                 SET content = ?, updated_at = CURRENT_TIMESTAMP
                                 WHERE uniform_resource_id = ?",
                            params![log.clone(), ur_id],
                        )?;
                    }
                    None => {
                        insert_result_log(
                            &tx,
                            log,
                            &payload.node_key,
                            (&device_id, &ingest_session_id),
                            persist_raw_logs,
                        )?;
                    }
                }
            } else {
                insert_result_log(
                    &tx,
                    log,
                    &payload.node_key,
                    (&device_id, &ingest_session_id),
                    persist_raw_logs,
                )?;
            }
        }

        tx.commit()?;

        return Ok(LogResponse {
            node_invalid: false,
        });
    }

    Ok(LogResponse { node_invalid: true })
}

// ids are device_id and ingest_session_id
fn insert_result_log(
    tx: &Transaction,
    data: &Value,
    node_key: &str,
    ids: (&str, &str),
    persist_raw_logs: bool,
) -> rusqlite::Result<()> {
    let uniform_resource_id: String = tx.query_row(
        INS_UR_SQL,
        params![
            ids.0,
            ids.1,
            &None::<String>,
            "osquery-ms:query-result",
            "json",
            data,
            {
                let mut hasher = Sha1::new();
                hasher.update(data.to_string().as_bytes());
                format!("{:x}", hasher.finalize())
            },
            data.to_string().len(),
            &None::<String>,
            &None::<String>,
            &None::<String>,
            &None::<String>,
            &None::<String>,
        ],
        |row| row.get(0),
    )?;

    if persist_raw_logs {
        tx.execute(
            "INSERT INTO uniform_resource_edge (
        graph_name,
        nature,
        node_id,
        uniform_resource_id,
        elaboration
    ) VALUES (
        ?, 
        ?,
        ?,
        ?,
        ? 
    ) ON CONFLICT (graph_name, nature, node_id, uniform_resource_id) DO UPDATE SET 
        elaboration = EXCLUDED.elaboration;",
            params![
                "osquery-ms",
                "ingest_osquery-ms",
                // we use node_key here for easy linkage between uniform_resource and ur_ingest_session_osquery_ms_log
                node_key,
                uniform_resource_id,
                None::<&String>
            ],
        )?;
    }
    Ok(())
}

fn add_log(
    tx: &Transaction,
    payload: &LogRequest,
    applied_filters: &Vec<String>,
) -> rusqlite::Result<String> {
    tx.query_row(
        OSQUERY_MS_LOG_INSERT_SQL,
        params![
            payload.node_key,
            payload.log_type,
            serde_json::to_string_pretty(&payload.data).unwrap(),
            serde_json::to_string(applied_filters).unwrap()
        ],
        |row| row.get(0),
    )
}

fn get_behaviour_and_device_id(
    node_key: &str,
    tx: &rusqlite::Transaction,
) -> rusqlite::Result<(String, String, String)> {
    tx.query_row(
        "SELECT b.behavior_conf_json, n.device_id, n.behavior_id
         FROM surveilr_osquery_ms_node n
         JOIN behavior b ON n.behavior_id = b.behavior_id
         WHERE n.node_key = ?1",
        rusqlite::params![node_key],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
    )
}

fn start_session(
    tx: &Transaction,
    behaviour_id: &str,
    device_id: &str,
    behavior_json: &str,
) -> rusqlite::Result<String> {
    tx.query_row(
        INS_UR_INGEST_SESSION_SQL,
        params![device_id, behaviour_id, behavior_json, json!({})],
        |row| row.get(0),
    )
}
