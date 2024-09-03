use clap::Args;
use deno_core::*;
use serde::Serialize;

#[derive(Debug, Args, Clone, Serialize)]
pub struct DenoRunArgs {
    pub file_path: String,
}

impl DenoRunArgs {
    pub fn run(&self) -> anyhow::Result<()> {
        let mut runtime = JsRuntime::new(RuntimeOptions::default());
        let source_code =
            std::fs::read_to_string(&self.file_path).expect("Failed to read the script file");
        let _filename = self.file_path.clone();
        if let Err(err) = runtime.execute_script("", source_code) {
            println!("{err}");
        };
        Ok(())
    }
}
