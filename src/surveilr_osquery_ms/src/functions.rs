use resource_serde::persist::DbConn;
use rusqlite::{functions::FunctionFlags, Result};
use std::sync::{Arc, Mutex};

use crate::{
    implementation::{enroll_node, fetch_config, process_log, EnrollNodeRequestConfig},
    ConfigResponse, EnrollRequest, EnrollResponse, HostDetails, LogRequest, LogResponse,
};

pub fn register_functions(dbc: Arc<Mutex<DbConn>>, secret: &str) -> Result<()> {
    let secret = secret.to_string();
    let dbc_clone = dbc.clone();

    {
        let binding = dbc.lock().unwrap();
        let conn = &binding.conn;

        conn.create_scalar_function(
            "surveilr_osquery_ms_enroll",
            3,
            FunctionFlags::SQLITE_UTF8,
            move |ctx| {
                assert_eq!(ctx.len(), 2, "called with unexpected number of arguments");

                let enroll_secret: String = ctx.get(0)?;
                let host_id: String = ctx.get(1)?;
                let behavior_name: Option<String> = ctx.get(2)?;

                let payload = EnrollRequest {
                    enroll_secret: enroll_secret.clone(),
                    host_identifier: host_id,
                    host_details: HostDetails { os_version: None, osquery_info: None },
                };

                let mut binding = dbc_clone.lock().map_err(|err| {
                    eprintln!("Failed to initialize DB transaction: {}", err);
                    rusqlite::Error::UserFunctionError(err.to_string().into())
                })?;

                let tx = binding.init(None, None).map_err(|err| {
                    eprintln!("Failed to initialize DB transaction: {}", err);
                    rusqlite::Error::UserFunctionError(err.into())
                })?;

                match surveilr_osquery_ms_enroll(&tx, &payload, &secret, behavior_name, None) {
                    Ok(response) => {
                        tx.commit()?;
                        Ok(serde_json::to_string(&response).unwrap())
                    }
                    Err(err) => {
                        eprintln!("Enrollment failed: {}", err);
                        Err(rusqlite::Error::UserFunctionError(Box::new(err)))
                    }
                }
            },
        )?;

        let dbc_clone = dbc.clone();
        conn.create_scalar_function(
            "surveilr_osquery_ms_fetch_config",
            1,
            FunctionFlags::SQLITE_UTF8,
            move |ctx| {
                assert_eq!(ctx.len(), 1, "called with unexpected number of arguments");

                let node_key: String = ctx.get(0)?;

                let mut binding = dbc_clone.lock().map_err(|err| {
                    eprintln!("Failed to initialize DB transaction: {}", err);
                    rusqlite::Error::UserFunctionError(err.to_string().into())
                })?;

                let tx = binding.init(None, None).map_err(|err| {
                    eprintln!("Failed to initialize DB transaction: {}", err);
                    rusqlite::Error::UserFunctionError(err.into())
                })?;

                match surveilr_osquery_ms_fetch_config(&tx, &node_key) {
                    Ok(response) => Ok(serde_json::to_string(&response).unwrap()),
                    Err(err) => {
                        eprintln!("Fetch config failed: {}", err);
                        Err(rusqlite::Error::UserFunctionError(Box::new(err)))
                    }
                }
            },
        )?;

        let dbc_clone = dbc.clone();
        conn.create_scalar_function(
            "surveilr_osquery_ms_add_log",
            2,
            FunctionFlags::SQLITE_UTF8,
            move |ctx| {
                assert_eq!(ctx.len(), 2, "called with unexpected number of arguments");

                let log_type: String = ctx.get(0)?;
                let node_key: String = ctx.get(1)?;
                let data: String = ctx.get(2)?;

                let payload = LogRequest {
                    log_type,
                    node_key,
                    data: serde_json::from_str(&data).map_err(|err| {
                        eprintln!("Failed to convert argument to JSON: {}", err);
                        rusqlite::Error::UserFunctionError(err.into())
                    })?,
                };

                let mut binding = dbc_clone.lock().map_err(|err| {
                    eprintln!("Failed to initialize DB transaction: {}", err);
                    rusqlite::Error::UserFunctionError(err.to_string().into())
                })?;

                let tx = binding.init(None, None).map_err(|err| {
                    eprintln!("Failed to initialize DB transaction: {}", err);
                    rusqlite::Error::UserFunctionError(err.into())
                })?;

                match surveilr_osquery_ms_add_log(tx, &payload) {
                    Ok(response) => Ok(serde_json::to_string(&response).unwrap()),
                    Err(err) => {
                        eprintln!("Add log failed: {}", err);
                        Err(rusqlite::Error::UserFunctionError(Box::new(err)))
                    }
                }
            },
        )?;
    }

    Ok(())
}

fn surveilr_osquery_ms_enroll(
    tx: &rusqlite::Transaction,
    payload: &EnrollRequest,
    enroll_secret: &str,
    behaviour_name: Option<String>,
    cell_name: Option<String>,
) -> Result<EnrollResponse> {
    enroll_node(
        tx,
        payload,
        enroll_secret,
        EnrollNodeRequestConfig {
            behaviour_name,
            notebook_name: cell_name,
            result_filters_notebook_name: None,
            policy_notebook_name: None
        },
    )
}

fn surveilr_osquery_ms_fetch_config(
    tx: &rusqlite::Transaction,
    node_key: &str,
) -> Result<ConfigResponse> {
    fetch_config(tx, node_key)
}

fn surveilr_osquery_ms_add_log(
    tx: rusqlite::Transaction,
    payload: &LogRequest,
) -> Result<LogResponse> {
    process_log(tx, payload, false, false)
}
