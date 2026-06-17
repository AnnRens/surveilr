use anyhow::Result;
use resource_serde::cmd::{McpArgs, McpCommands};
use resource_serde::mcp::McpServer;

#[derive(Debug, Default)]
pub struct Mcp {}

impl Mcp {
    pub async fn execute(&self, _cli: &crate::Cli, args: &McpArgs) -> Result<()> {
        // Apply profile if specified
        let args = if let Some(profile_name) = self.extract_profile_from_command(&args.command) {
            self.apply_profile_to_mcp_args(args, profile_name)?
        } else {
            args.clone()
        };

        match &args.command {
            McpCommands::Server { state_db_fs_path, .. } => {
                let server = McpServer::new(state_db_fs_path.clone());
                server.start().await
            }
            McpCommands::List { state_db_fs_path, limit, .. } => {
                self.list_capabilities(state_db_fs_path, *limit).await
            }
            McpCommands::Skill { state_db_fs_path, .. } => {
                self.generate_skill_md(state_db_fs_path).await
            }
        }
    }

    fn extract_profile_from_command<'a>(&self, cmd: &'a McpCommands) -> Option<&'a str> {
        match cmd {
            McpCommands::Server { profile, .. } => profile.as_deref(),
            McpCommands::List { profile, .. } => profile.as_deref(),
            McpCommands::Skill { profile, .. } => profile.as_deref(),
        }
    }

    fn apply_profile_to_mcp_args(
        &self,
        args: &McpArgs,
        profile_name: &str,
    ) -> Result<McpArgs> {
        use crate::profile::Profile;

        // Load profile
        let profile = Profile::load_profile(profile_name)?;

        // Clone args and reconstruct the enum with merged values
        let merged_command = match &args.command {
            McpCommands::Server { profile: _, state_db_fs_path } => {
                // Apply database path if it wasn't explicitly set
                let merged_db_path = if let Some(db_path) = &profile.state_db_fs_path {
                    if state_db_fs_path == "resource-surveillance.sqlite.db" {
                        db_path.clone()
                    } else {
                        state_db_fs_path.clone()
                    }
                } else {
                    state_db_fs_path.clone()
                };

                McpCommands::Server {
                    profile: Some(profile_name.to_string()),
                    state_db_fs_path: merged_db_path,
                }
            }
            McpCommands::List { profile: _, state_db_fs_path, limit } => {
                // Apply database path if it wasn't explicitly set
                let merged_db_path = if let Some(db_path) = &profile.state_db_fs_path {
                    if state_db_fs_path == "resource-surveillance.sqlite.db" {
                        db_path.clone()
                    } else {
                        state_db_fs_path.clone()
                    }
                } else {
                    state_db_fs_path.clone()
                };

                McpCommands::List {
                    profile: Some(profile_name.to_string()),
                    state_db_fs_path: merged_db_path,
                    limit: *limit,
                }
            }
            McpCommands::Skill { profile: _, state_db_fs_path } => {
                // Apply database path if it wasn't explicitly set
                let merged_db_path = if let Some(db_path) = &profile.state_db_fs_path {
                    if state_db_fs_path == "resource-surveillance.sqlite.db" {
                        db_path.clone()
                    } else {
                        state_db_fs_path.clone()
                    }
                } else {
                    state_db_fs_path.clone()
                };

                McpCommands::Skill {
                    profile: Some(profile_name.to_string()),
                    state_db_fs_path: merged_db_path,
                }
            }
        };

        Ok(McpArgs {
            command: merged_command,
        })
    }

    async fn list_capabilities(&self, db_path: &str, limit: Option<usize>) -> Result<()> {
        use resource_serde::mcp::resources::list_available_resources;
        use resource_serde::mcp::tools::list_available_tools;
        use rusqlite::Connection;

        println!("MCP Capabilities for: {}", db_path);
        println!();

        let conn = Connection::open(db_path)?;

        // List resources
        println!("📚 Resources:");
        let resources = list_available_resources(&conn)?;

        // When limiting, skip the schema resource and show the N most recent dynamic resources
        // The limit is meant for discovering recent table activity, not for viewing schema
        let resources_to_show = if let Some(lim) = limit {
            resources
                .into_iter()
                .filter(|r| {
                    // Exclude schema resource from limited results
                    let uri = r["uri"].as_str().unwrap_or("");
                    uri != "rssd://schema"
                })
                .take(lim)
                .collect::<Vec<_>>()
        } else {
            resources
        };

        for resource in resources_to_show {
            let uri = resource["uri"].as_str().unwrap_or("");
            let name = resource["name"].as_str().unwrap_or("");
            let description = resource["description"].as_str().unwrap_or("");
            println!("  • {} - {}", uri, name);
            println!("    {}", description);
        }

        println!();

        // List tools
        println!("🔧 Tools:");
        let tools = list_available_tools();

        // When limiting, take the first N items
        let tools_to_show = if let Some(lim) = limit {
            tools.into_iter().take(lim).collect::<Vec<_>>()
        } else {
            tools
        };
        for tool in tools_to_show {
            let name = tool["name"].as_str().unwrap_or("");
            let description = tool["description"].as_str().unwrap_or("");
            println!("  • {}", name);
            println!("    {}", description);
        }

        println!();
        println!("Start MCP server with: surveilr mcp server -d {}", db_path);

        Ok(())
    }

    async fn generate_skill_md(&self, db_path: &str) -> Result<()> {
        use resource_serde::mcp::skill::generate_skill_md;
        use rusqlite::Connection;

        let conn = Connection::open(db_path)?;
        let skill_md = generate_skill_md(&conn)?;

        // Output to STDOUT
        println!("{}", skill_md);

        Ok(())
    }
}
