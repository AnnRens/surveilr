use std::net::ToSocketAddrs;
use std::path::PathBuf;
use crate::endpoints::config::config;
use crate::endpoints::enroll::enroll;
use crate::endpoints::log::log;
use crate::OsqueryMsArgs;
use anyhow::{anyhow, Context};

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
}

// async fn request_logger<B>(mut req: Request<B>, next: Next) -> Response {
//     let method = req.method().clone();
//     let uri = req.uri().clone();
//     let start = Instant::now();

//     let body_bytes = to_bytes(req.body(), usize::MAX).await.unwrap_or_default();
//     let body_str = String::from_utf8_lossy(&body_bytes);

//     *req.body_mut() = Body::from(body_bytes);

//     let response = next.run(req).await;

//     let duration = start.elapsed();

//     println!(
//         "{} {} body: {} status: {} duration: {:.2?}",
//         method,
//         uri,
//         body_str,
//         response.status(),
//         duration
//     );

//     response
// }

pub async fn start(args: &OsqueryMsArgs) -> anyhow::Result<()> {
    let db_conn = DbConn::new(&args.state_db_fs_path, 0, None).with_context(|| {
        format!(
            "[osquery_ms server] SQLite transaction in {}",
            args.state_db_fs_path
        )
    })?;

    let app_state = AppState {
        db: Arc::new(Mutex::new(db_conn)),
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
        .route("/logger", post(log))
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
