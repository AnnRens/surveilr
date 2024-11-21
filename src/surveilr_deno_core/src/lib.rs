use clap::Args;
use rustyscript::{json_args, Module, Runtime};
use serde::Serialize;

#[derive(Debug, Args, Clone, Serialize)]
pub struct DenoRunArgs {
    pub file_path: String,
}

impl DenoRunArgs {
    pub async fn run(&self) -> anyhow::Result<()> {
        let file_path = self.file_path.clone();
        tokio::task::spawn_blocking(move || {
            let module = Module::load(&file_path)?;
            Runtime::execute_module(&module, vec![], Default::default(), json_args!())
        })
        .await??;
        Ok(())
    }
}
