use clap::Args;
use deno_ast::{parse_module, EmitOptions, ModuleSpecifier, ParseParams, TranspileOptions};
use deno_core::*;
use deno_runtime::deno_permissions::PermissionsContainer;
use deno_runtime::worker::MainWorker;
use deno_runtime::worker::WorkerOptions;
use serde::Serialize;
use std::path::Path;
use std::rc::Rc;

#[derive(Debug, Args, Clone, Serialize)]
pub struct DenoRunArgs {
    pub file_path: String,
}

impl DenoRunArgs {
    pub async fn run(&self) -> anyhow::Result<()> {
        let file_path_box: Box<str> = self.file_path.clone().into_boxed_str();
        let file_path_static: &'static str = Box::leak(file_path_box);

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

        let js_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("surveilr_deno_core/src/dummy.js");
        let main_module = ModuleSpecifier::from_file_path(js_path).unwrap();

        let mut worker = MainWorker::bootstrap_from_options(
            main_module.clone(),
            PermissionsContainer::allow_all(),
            WorkerOptions {
                module_loader: Rc::new(FsModuleLoader),
                extensions: vec![],
                ..Default::default()
            },
        );

        // worker.execute_main_module(&main_module).await?;
        if let Err(err) = worker.execute_script(file_path_static, code.text.into()) {
            println!("{err}");
        } // worker.run_event_loop(false).await?;
        Ok(())
    }
}
