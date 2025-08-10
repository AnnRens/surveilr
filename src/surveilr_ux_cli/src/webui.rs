use std::{env, fs::File, net::ToSocketAddrs};

use anyhow::{anyhow, Result};
use openidconnect::IssuerUrl;
use opentelemetry::{trace::get_active_span, KeyValue};
use resource_serde::cmd::WebUiArgs;
use sqlpage::{
    app_config::AppConfig,
    cli::arguments::Cli,
    webserver, AppState,
};
use tracing::debug;

#[derive(Debug, Default)]
pub struct WebUi {}

impl WebUi {
    pub async fn execute(&self, args: &WebUiArgs) -> Result<()> {
        // Run everything within a LocalSet context
        let local = tokio::task::LocalSet::new();
        local.run_until(self.start(args)).await
    }

    fn database_url(&self, db_fs_path: &str) -> Result<String> {
        let prefix = "sqlite://".to_owned();
        let cwd = std::env::current_dir().unwrap_or_default();
        let db_path = cwd.join(db_fs_path);

        if !db_path.exists() {
            File::create(&db_path).map_err(|e| anyhow!("Failed to create database file: {e}"))?;
        }

        Ok(prefix + db_path.to_str().unwrap())
    }

    async fn start(&self, args: &WebUiArgs) -> Result<()> {
        // Initialize rustls crypto provider
        let _ = rustls::crypto::ring::default_provider().install_default();

        if env::var("SQLPAGE_SITE_PREFIX").is_err() {
            env::set_var("SQLPAGE_SITE_PREFIX", "");
        }

        let sqlpage_cli = Cli {
            web_root: None,
            config_dir: None,
            config_file: None,
            command: None,
        };
        let mut app_config = AppConfig::from_cli(&sqlpage_cli)?;

        let addr = format!("{}:{}", args.host, args.port)
            .to_socket_addrs()?
            .next();

        app_config.listen_on = addr;
        app_config.database_url = self.database_url(&args.state_db_fs_path)?;
        // we use this to enable sqlpage.exec() to call surveilr from the web-ui
        app_config.allow_exec = true;

        // Configure OIDC SSO if parameters are provided
        if let (Some(issuer_url), Some(client_id), Some(client_secret)) = (
            &args.oidc_issuer_url,
            &args.oidc_client_id,
            &args.oidc_client_secret,
        ) {
            app_config.oidc_issuer_url = Some(IssuerUrl::new(issuer_url.clone())?);
            app_config.oidc_client_id = client_id.clone();
            app_config.oidc_client_secret = Some(client_secret.clone());
        }

        debug!("Starting with the following configuration: {app_config:#?}");
        get_active_span(|span| {
            span.add_event(
                "sqlpage config",
                vec![KeyValue::new(
                    app_config.database_url.clone(),
                    format!("{app_config:#?}"),
                )],
            )
        });

        let state = AppState::init(&app_config).await?;
        webserver::database::migrations::apply(&app_config, &state.db).await?;

        println!("Starting server...");

        let sqlpage_url = self.log_welcome_message(&app_config);
        if args.open {
            open::that(&sqlpage_url)?;
        }

        // Run SQLPage server - now within LocalSet context
        webserver::http::run_server(&app_config, state).await?;

        Ok(())
    }

    fn log_welcome_message(&self, config: &AppConfig) -> String {
        // Don't show 0.0.0.0 as the host, show the actual IP address
        let http_addr = config
            .listen_on()
            .to_string()
            .replace("127.0.0.1", "localhost");

        let sqlpage_url = if let Some(domain) = &config.https_domain {
            format!("https://{domain}")
        } else {
            format!("http://{http_addr}")
        };

        println!("Server started successfully. \nRSSD Web UI is now running on {sqlpage_url}");
        sqlpage_url
    }
}