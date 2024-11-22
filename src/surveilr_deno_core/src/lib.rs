use clap::Args;
use rustyscript::{json_args, Module, Runtime, RuntimeOptions};
use serde::Serialize;
use tokio::fs::canonicalize;

#[derive(Debug, Args, Clone, Serialize)]
pub struct DenoRunArgs {
    pub file_path: String,
}

impl DenoRunArgs {
    pub async fn run(&self) -> anyhow::Result<()> {
        let file_path = self.file_path.clone();
        let path = canonicalize(file_path).await?;
        tokio::task::spawn_blocking(move || -> anyhow::Result<()> {
            let module = Module::load(path)?;
            Runtime::execute_module::<()>(
                &module,
                vec![],
                RuntimeOptions {
                    default_entrypoint: Some("load".to_string()),
                    ..Default::default()
                },
                json_args!(),
            )?;
            Ok(())
        })
        .await??;
        Ok(())
    }
}
