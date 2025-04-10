use crate::cmd::OsqueryMsArgs;
use crate::endpoint::{
    carve_block, carve_init, config, distributed_read_endpoint, distributed_write_endpoint, enroll,
    enrollment_secret_prime, logger,
};
use crate::functions::register_functions;
use crate::Carver;
use anyhow::{anyhow, Context};
use std::collections::HashMap;
use std::fs;
use std::net::ToSocketAddrs;
use std::path::PathBuf;
use tower_http::services::ServeFile;

use axum::routing::get;
use axum::{
    extract::Host,
    handler::HandlerWithoutStateExt,
    http::{StatusCode, Uri},
    response::Redirect,
    routing::post,
    BoxError, Router,
};
use axum_server::tls_rustls::RustlsConfig;
use resource_serde::persist::DbConn;
use std::sync::{Arc, Mutex};
use tokio_rustls::rustls::crypto::aws_lc_rs;

#[derive(Debug, Clone)]
pub struct AppState {
    pub db: Arc<Mutex<DbConn>>,
    pub enroll_secret: String,
    pub behavior_name: Option<String>,
    pub notebook_name: Option<String>,
    pub result_filters_notebook_name: Option<String>,
    pub policy_notebook_name: Option<String>,
    pub persist_status_logs: bool,
    pub persist_raw_result_logs: bool,
    pub carver: Carver,
}

fn normalize_path(path: &str) -> std::io::Result<String> {
    let path_buf = std::path::Path::new(path);
    let absolute_path = if !path_buf.is_absolute() {
        std::env::current_dir()?.join(path_buf)
    } else {
        path_buf.to_path_buf()
    };

    let absolute_path_str = absolute_path.to_string_lossy().into_owned();

    if !absolute_path.exists() {
        fs::create_dir_all(&absolute_path)?;
        println!("Created directory: {}", absolute_path_str);
    }

    Ok(absolute_path_str)
}

pub async fn start(args: &OsqueryMsArgs) -> anyhow::Result<()> {
    let db_conn = DbConn::new(&args.state_db_fs_path, 0, None).with_context(|| {
        format!(
            "[osquery_ms server] SQLite transaction in {}",
            args.state_db_fs_path
        )
    })?;

    let db_conn = Arc::new(Mutex::new(db_conn));
    register_functions(db_conn.clone(), &args.enroll_secret).map_err(|err| anyhow!("{err}"))?;

    let app_state = AppState {
        db: db_conn.clone(),
        enroll_secret: args.enroll_secret.clone(),
        behavior_name: args.behavior.clone(),
        notebook_name: Some(args.notebook_name.clone()),
        result_filters_notebook_name: Some(args.result_filters_notebook_name.clone()),
        policy_notebook_name: Some(args.policy_notebook_name.clone()),
        persist_status_logs: args.persist_status_logs,
        persist_raw_result_logs: args.persist_raw_result_logs,
        carver: Carver {
            carve_dir: normalize_path(&args.carve_dir)?,
            file_carve_map: Arc::new(Mutex::new(HashMap::new())),
            carve_max_size: args.carve_max_size,
            carve_max_blocks: args.carve_max_blocks,
        },
    };

    let provider = aws_lc_rs::default_provider();
    provider
        .install_default()
        .map_err(|err| anyhow!("{err:#?}"))?;

    let cert_path = PathBuf::from(args.cert.clone());
    let key_path = PathBuf::from(args.key.clone());
    let host = args.host.clone();
    let https_port = args.port;
    let http_port = args.http_port;

    let app = Router::new()
        .route("/", get(|| async { "Hello, World!" }))
        .route("/enroll", post(enroll))
        .route("/config", post(config))
        .route("/logger", post(logger))
        .route("/asset/enroll/secret-prime", get(enrollment_secret_prime))
        .route_service(
            "/asset/enroll/cert-prime.pem",
            ServeFile::new(args.cert.clone()),
        )
        .route("/distributed_read", post(distributed_read_endpoint))
        .route("/distributed_write", post(distributed_write_endpoint))
        .route("/carve_init", post(carve_init))
        .route("/carve_block", post(carve_block))
        // .layer(middleware::from_fn(request_logger))
        .with_state(app_state);

    let config = RustlsConfig::from_pem_file(cert_path, key_path).await?;

    let https_addr = format!("{}:{}", args.host, args.port)
        .to_socket_addrs()?
        .next()
        .ok_or_else(|| anyhow::anyhow!("Failed to parse https address"))?;

    println!("Listening on https://{}", https_addr);

    tokio::spawn(redirect_http_to_https(
        host,
        Ports {
            https: https_port,
            http: http_port,
        },
    ));

    axum_server::bind_rustls(https_addr, config)
        .serve(app.into_make_service())
        .await
        .expect("Failed to start HTTPS server");

    Ok(())
}

#[derive(Clone, Copy)]
struct Ports {
    http: u16,
    https: u16,
}

async fn redirect_http_to_https(host: String, ports: Ports) {
    fn make_https(host: String, uri: Uri, ports: Ports) -> Result<Uri, BoxError> {
        let mut parts = uri.into_parts();

        parts.scheme = Some(axum::http::uri::Scheme::HTTPS);

        if parts.path_and_query.is_none() {
            parts.path_and_query = Some("/".parse().unwrap());
        }

        let https_host = host.replace(&ports.http.to_string(), &ports.https.to_string());
        parts.authority = Some(https_host.parse()?);

        Ok(Uri::from_parts(parts)?)
    }

    let redirect = move |Host(host): Host, uri: Uri| async move {
        match make_https(host, uri, ports) {
            Ok(uri) => Ok(Redirect::permanent(&uri.to_string())),
            Err(error) => {
                eprintln!("failed to convert URI to HTTPS, {}", error);
                Err(StatusCode::BAD_REQUEST)
            }
        }
    };

    let addr = format!("{}:{}", &host, ports.http)
        .to_socket_addrs()
        .unwrap()
        .next()
        .ok_or_else(|| anyhow::anyhow!("Failed to parse https address"))
        .unwrap();

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    println!("Listening on http://{}", addr);

    axum::serve(listener, redirect.into_make_service())
        .await
        .unwrap();
}
