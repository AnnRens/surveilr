use axum::{extract::State, Json};
use common::{DEVICE};
use resource_serde::{behaviour::Behaviour, persist::upserted_device};
use rusqlite::params;

use crate::server::AppState;

use super::{
    EnrollRequest, EnrollResponse, OSQUERY_MS_NODE_INSERT_SQL,
};

pub async fn enroll(
    State(state): State<AppState>,
    Json(payload): Json<EnrollRequest>,
) -> Json<EnrollResponse> {
    let db = state.db.clone();
    let enroll_secret = "secret123";

    if payload.enroll_secret != enroll_secret {
        eprintln!(
            "Failed verification with secret key, got: {}",
            payload.enroll_secret
        );
        return Json(EnrollResponse {
            node_key: None,
            node_invalid: true,
        });
    }

    let db_clone = db.clone();

    let mut db = db_clone.lock().unwrap();
    let tx = db.init(None, None).unwrap();
    let (device_id, _) = upserted_device(&tx, &DEVICE).unwrap();

    let config_json = r#"{"tls_proc":  {"query": "select * from processes", "interval": 60}}"#;
    let behaviour = Behaviour {
        osquery_ms: serde_json::from_str(config_json).unwrap(),
        ..Default::default()
    };
    let behavior_id = match behaviour.save(
        &tx,
        &device_id,
        &format!("osquery-ms-{}", payload.host_identifier),
    ) {
        Ok(id) => id,
        Err(err) => {
            eprintln!("Failed to create behaviour: {}", err);
            return Json(EnrollResponse {
                node_key: None,
                node_invalid: true,
            });
        }
    };

    let insert_result = tx.query_row(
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
            behavior_id
        ],
        |row| row.get::<_, String>(0),
    );

    if let Err(err) = insert_result {
        eprintln!("Failed to insert node into database: {}", err);
        return Json(EnrollResponse {
            node_key: None,
            node_invalid: true,
        });
    };

    let node_key = insert_result.unwrap();

    // if let Err(err) = tx.execute(OSQUERY_MS_CONFIG_INSERT_SQL, params![node_key, config_json]) {
    //     eprintln!("Failed to add config data for node: {err}",);
    //     return Json(EnrollResponse {
    //         node_key: None,
    //         node_invalid: true,
    //     });
    // }

    if let Err(err) = tx.commit() {
        eprintln!("Failed to commit transaction: {}", err);
        return Json(EnrollResponse {
            node_key: None,
            node_invalid: true,
        });
    };

    Json(EnrollResponse {
        node_key: Some(node_key),
        node_invalid: false,
    })
}
