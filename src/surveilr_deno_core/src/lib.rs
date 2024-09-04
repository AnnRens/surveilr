use clap::Args;
use deno_ast::{parse_module, EmitOptions, ModuleSpecifier, ParseParams, TranspileOptions};
use deno_core::*;
use deno_runtime::deno_permissions::PermissionsContainer;
use deno_runtime::worker::MainWorker;
use deno_runtime::worker::WorkerOptions;
use directories_next::ProjectDirs;
use serde::Serialize;
use std::rc::Rc;
use std::{fs, path::Path};
use tokio::task::LocalSet;

#[derive(Debug, Args, Clone, Serialize)]
pub struct DenoRunArgs {
    pub file_path: String,
}

impl DenoRunArgs {
    pub async fn run(&self) -> anyhow::Result<()> {
        let project_dirs = ProjectDirs::from("com", "yourcompany", "surveilr")
            .expect("Could not determine project directories");

        let data_dir = project_dirs.data_dir().join("transpiled/scripts");
        if !data_dir.exists() {
            fs::create_dir_all(&data_dir)?;
        }

        let script_name = Path::new(&self.file_path)
            .file_name()
            .expect("Failed to get script name")
            .to_str()
            .expect("Failed to convert script name to str");

        let output_js_path = data_dir.join(script_name).with_extension("js");

        if output_js_path.exists() {
            fs::remove_file(&output_js_path)?;
        }

        let source_code =
            fs::read_to_string(&self.file_path).expect("Failed to read the script file");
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

        fs::write(&output_js_path, &code.text)?;

        let main_module = ModuleSpecifier::from_file_path(&output_js_path).unwrap();

        let mut worker = MainWorker::bootstrap_from_options(
            main_module.clone(),
            PermissionsContainer::allow_all(),
            WorkerOptions {
                module_loader: Rc::new(deno_core::FsModuleLoader),
                extensions: vec![],
                ..Default::default()
            },
        );

        let local = LocalSet::new();

        local
            .run_until(async move {
                if let Err(err) = worker.execute_main_module(&main_module).await {
                    eprintln!("Error executing main module: {err}");
                }

                if let Err(err) = worker.run_event_loop(false).await {
                    eprintln!("Error running event loop: {err}");
                }

                Ok(())
            })
            .await
    }
}
