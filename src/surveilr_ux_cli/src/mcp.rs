use anyhow::Result;
use resource_serde::cmd::{McpArgs, McpCommands};
use resource_serde::mcp::McpServer;

#[derive(Debug, Default)]
pub struct Mcp {}

impl Mcp {
    pub async fn execute(&self, _cli: &crate::Cli, args: &McpArgs) -> Result<()> {
        match &args.command {
            McpCommands::Server { state_db_fs_path } => {
                let server = McpServer::new(state_db_fs_path.clone());
                server.start().await
            }
            McpCommands::List { state_db_fs_path, limit } => {
                self.list_capabilities(state_db_fs_path, *limit).await
            }
            McpCommands::Skill { state_db_fs_path } => {
                self.generate_skill_md(state_db_fs_path).await
            }
        }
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
