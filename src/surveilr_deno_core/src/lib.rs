use clap::Args;
use deno_ast::{parse_module, EmitOptions, ModuleSpecifier, ParseParams, TranspileOptions};
use deno_core::*;
use serde::Serialize;

#[derive(Debug, Args, Clone, Serialize)]
pub struct DenoRunArgs {
    pub file_path: String,
}

impl DenoRunArgs {
    pub fn run(&self) -> anyhow::Result<()> {
        let source_code =
            std::fs::read_to_string(&self.file_path).expect("Failed to read the script file");
        let parsed_source = parse_module(ParseParams {
            specifier: ModuleSpecifier::from_file_path(&self.file_path).unwrap(),
            text: source_code.into(),
            media_type: deno_ast::MediaType::TypeScript,
            capture_tokens: true,
            scope_analysis: true,
            maybe_syntax: None,
        })?;

        let transpiled_code = parsed_source.transpile(
            &TranspileOptions {
                use_ts_decorators: true,
                ..Default::default()
            },
            &EmitOptions::default(),
        )?;
        let code = transpiled_code.into_source().into_string()?;
        
        let mut runtime = JsRuntime::new(RuntimeOptions::default());
        let _filename = self.file_path.clone();
        if let Err(err) = runtime.execute_script("", code.text) {
            println!("{err}");
        };
        Ok(())
    }
}
