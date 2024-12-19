use std::{net::SocketAddr, path::PathBuf};

use crate::OsqueryMsArgs;
use anyhow::anyhow;
use anyhow::Context;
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
use rusqlite::Connection;
use std::sync::Arc;
use tokio::sync::Mutex;
use tokio_rustls::rustls::crypto::aws_lc_rs;

#[derive(Debug, Clone)]
struct AppState {
    db: Arc<Mutex<Connection>>,
}

async fn hello() {}

pub async fn start(args: &OsqueryMsArgs) -> anyhow::Result<()> {
    let db_conn = DbConn::new(&args.state_db_fs_path, 0, None).with_context(|| {
        format!(
            "[osquery_ms server] SQLite transaction in {}",
            args.state_db_fs_path
        )
    })?;

    let app_state = AppState {
        db: Arc::new(Mutex::new(db_conn.conn)),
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
        .route("/enroll", post(hello))
        .with_state(app_state);

    let config = RustlsConfig::from_pem_file(cert_path, key_path).await?;

    let https_addr = SocketAddr::new(host.parse()?, https_port);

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

    let addr = SocketAddr::new(host.parse().unwrap(), ports.http);
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    println!("listening on {}", listener.local_addr().unwrap());
    axum::serve(listener, redirect.into_make_service())
        .await
        .unwrap();
}
