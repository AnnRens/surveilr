use resource_serde::persist::DbConn;
use rusqlite::{functions::FunctionFlags, Result};
use std::sync::{Arc, Mutex};

use crate::{implementation::enroll_node, EnrollRequest, EnrollResponse, HostDetails};

pub fn register_functions(dbc: Arc<Mutex<DbConn>>, secret: &str) -> Result<()> {
    let secret = secret.to_string();
    let dbc_clone = dbc.clone();

    {
        let binding = dbc.lock().unwrap();
        let conn = &binding.conn;

        conn.create_scalar_function(
            "surveilr_osquery_ms_enroll",
            2,
            FunctionFlags::SQLITE_UTF8,
            move |ctx| {
                assert_eq!(ctx.len(), 2, "called with unexpected number of arguments");

                let enroll_secret: String = ctx.get(0)?;
                let host_id: String = ctx.get(1)?;

                let payload = EnrollRequest {
                    enroll_secret: enroll_secret.clone(),
                    host_identifier: host_id,
                    host_details: HostDetails { os_version: None },
                };

                let mut binding = dbc_clone.lock().map_err(|err| {
                    eprintln!("Failed to initialize DB transaction: {}", err);
                    rusqlite::Error::UserFunctionError(err.to_string().into())
                })?;

                let tx = binding.init(None, None).map_err(|err| {
                    eprintln!("Failed to initialize DB transaction: {}", err);
                    rusqlite::Error::UserFunctionError(err.into())
                })?;

                match surveilr_osquery_ms_enroll(&tx, &payload, &secret) {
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
    }

    Ok(())
}

fn surveilr_osquery_ms_enroll(
    tx: &rusqlite::Transaction,
    payload: &EnrollRequest,
    enroll_secret: &str,
) -> Result<EnrollResponse> {
    enroll_node(tx, payload, enroll_secret)
}
