use clap::Args;
use deno_core::{JsRuntime, RuntimeOptions};
use serde::Serialize;
use tokio::fs;

#[derive(Debug, Args, Clone, Serialize)]
pub struct DenoRunArgs {
    #[arg(help = "Path to the TypeScript/JavaScript file to execute")]
    pub file_path: String,
}

impl DenoRunArgs {
    pub async fn run(&self) -> anyhow::Result<()> {
        let file_path = self.file_path.clone();
        let code = fs::read_to_string(&file_path).await?;
        
        tokio::task::spawn_blocking(move || -> anyhow::Result<()> {
            let mut runtime = JsRuntime::new(RuntimeOptions::default());
            
            // Check if this is a TypeScript file
            let _is_typescript = file_path.ends_with(".ts") || file_path.ends_with(".tsx");
            
            // Check if the script uses imports (needs full Deno runtime)
            let has_imports = code.contains("import ") || code.contains("from \"http") || code.contains("Deno.");
            
            if has_imports {
                // Fall back to system Deno for complex scripts
                return Self::execute_with_system_deno(&file_path);
            }
            
            // Execute simple scripts with deno_core
            let result = runtime.execute_script("<anon>", code);
            
            match result {
                Ok(_) => {
                    // Try to call a 'load' function if it exists
                    let load_result = runtime.execute_script(
                        "call_load", 
                        r#"
                        try {
                            if (typeof load === 'function') {
                                load();
                            } else if (typeof main === 'function') {
                                main();
                            }
                        } catch (e) {
                            // Function doesn't exist or failed, that's okay
                        }
                        "#.to_string()
                    );
                    
                    // We don't need to handle the result as it's optional
                    let _ = load_result;
                }
                Err(e) => {
                    return Err(anyhow::anyhow!("Failed to execute script: {}", e));
                }
            }
            
            Ok(())
        })
        .await??;
        
        Ok(())
    }

    fn execute_with_system_deno(file_path: &str) -> anyhow::Result<()> {
        use std::process::Command;
        
        println!("Script contains imports, falling back to system Deno...");
        
        let output = Command::new("deno")
            .arg("run")
            .arg("--allow-all") // Equivalent to -A
            .arg(file_path)
            .output();
            
        match output {
            Ok(result) => {
                if result.status.success() {
                    // Print the output from the script
                    if !result.stdout.is_empty() {
                        println!("{}", String::from_utf8_lossy(&result.stdout));
                    }
                    Ok(())
                } else {
                    let stderr = String::from_utf8_lossy(&result.stderr);
                    Err(anyhow::anyhow!("Deno execution failed: {}", stderr))
                }
            }
            Err(e) => {
                Err(anyhow::anyhow!("Failed to execute system Deno (is it installed?): {}", e))
            }
        }
    }
}
