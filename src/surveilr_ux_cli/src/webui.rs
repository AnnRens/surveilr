use std::{env, fs::{File, create_dir_all}, io::Write, net::ToSocketAddrs, path::Path};

use anyhow::{anyhow, Result};
use openidconnect::IssuerUrl;
use opentelemetry::{trace::get_active_span, KeyValue};
use resource_serde::cmd::WebUiArgs;
use resource_serde::functions::sqlean_extensions;
use resource_serde::persist::DbConn;
use resource_serde::script::Script;
use sqlpage::{
    app_config::AppConfig,
    cli::arguments::Cli,
    webserver, AppState,
};
use tracing::debug;

#[derive(Debug, Default)]
pub struct WebUi {}

impl WebUi {
    pub async fn execute(&self, args: &WebUiArgs, lifecycle_sql: Option<Script>) -> Result<()> {
        // Apply profile if specified
        let args = if let Some(profile_name) = &args.profile {
            self.apply_profile_to_webui_args(args, profile_name)?
        } else {
            args.clone()
        };

        // Run everything within a LocalSet context
        let local = tokio::task::LocalSet::new();
        local.run_until(self.start(&args, lifecycle_sql)).await
    }

    fn apply_profile_to_webui_args(
        &self,
        args: &WebUiArgs,
        profile_name: &str,
    ) -> Result<WebUiArgs> {
        use crate::profile::Profile;
        let profile = Profile::load_profile(profile_name)?;
        let mut merged_args = args.clone();

        // Apply database path if it wasn't explicitly set (check if it's still the default)
        if let Some(db_path) = profile.state_db_fs_path {
            if args.state_db_fs_path == "resource-surveillance.sqlite.db" {
                merged_args.state_db_fs_path = db_path;
            }
        }

        Ok(merged_args)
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

    fn create_sql_eval_endpoint(&self, endpoint_path: &str, _token: &Option<String>) -> Result<()> {
        // Get the SQL content from embedded file
        let sql_content = include_str!("../../resource_serde/src/sql_eval_endpoint.sql");
        
        // Create file path - remove leading slash if present
        let file_path = endpoint_path.trim_start_matches('/');
        
        // Create any necessary directories
        if let Some(parent) = Path::new(file_path).parent() {
            if parent != Path::new("") {
                create_dir_all(parent).map_err(|e| anyhow!("Failed to create directory structure: {e}"))?;
            }
        }
        
        // Write the SQL file
        let mut file = File::create(file_path).map_err(|e| anyhow!("Failed to create SQL eval endpoint file: {e}"))?;
        file.write_all(sql_content.as_bytes()).map_err(|e| anyhow!("Failed to write SQL eval endpoint: {e}"))?;
        
        debug!("Created SQL eval endpoint file: {}", file_path);
        Ok(())
    }

    async fn start(&self, args: &WebUiArgs, lifecycle_sql: Option<Script>) -> Result<()> {
        // Initialize rustls crypto provider
        let _ = rustls::crypto::ring::default_provider().install_default();

        if env::var("SQLPAGE_SITE_PREFIX").is_err() {
            env::set_var("SQLPAGE_SITE_PREFIX", "");
        }

        let db_url = self.database_url(&args.state_db_fs_path)?;
        env::set_var("DATABASE_URL", &db_url);

        // Initialize the database with lifecycle SQL if provided
        if lifecycle_sql.is_some() {
            debug!("Initializing database with custom lifecycle SQL");
            let mut dbc = DbConn::new(&args.state_db_fs_path, 0, None)?;
            let tx = dbc.init(None, lifecycle_sql)?;
            tx.commit()?;
            debug!("Database initialization completed");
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

        // Initialize sqlean extensions globally before creating AppState
        // This ensures that any SQLite connections created afterward will have access to the extensions
        sqlean_extensions();
        debug!("Initialized sqlean extensions globally");
        
        let state = AppState::init(&app_config).await?;
        webserver::database::migrations::apply(&app_config, &state.db).await?;

        // Create SQL eval endpoint if requested
        if let Some(endpoint_path) = &args.allow_sql_eval {
            self.create_sql_eval_endpoint(endpoint_path, &args.sql_eval_token)?;
            debug!("Created SQL eval endpoint at: {}", endpoint_path);
        }

        // Set environment variable for token if provided
        if let Some(token) = &args.sql_eval_token {
            env::set_var("SURVEILR_SQL_EVAL_TOKEN", token);
            debug!("Set SQL eval authentication token");
        }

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