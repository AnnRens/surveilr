use anyhow::{Context, Result};
use rmcp::{
    model::{CallToolResult, Content, Implementation, ProtocolVersion, ServerCapabilities, ServerInfo},
    tool, transport::stdio, Error as McpError, ServerHandler, ServiceExt,
};
use rusqlite::Connection;
use std::path::Path;
use std::sync::Arc;
use tokio::sync::Mutex;

use super::resources::{
    get_sample_resource, get_schema_resource, get_table_resource,
};
use super::tools::{execute_query_sql, get_table_stats, query_ontology_concept, explore_ontology_relationships, list_ontology_classes};

#[derive(Clone, Debug)]
pub struct McpServer {
    db_path: Arc<Mutex<String>>,
}

impl McpServer {
    pub fn new(db_path: String) -> Self {
        Self {
            db_path: Arc::new(Mutex::new(db_path)),
        }
    }

    pub async fn start(&self) -> Result<()> {
        // Verify database exists
        let db_path_guard = self.db_path.lock().await;
        if !Path::new(db_path_guard.as_str()).exists() {
            return Err(anyhow::anyhow!("Database file not found: {}", *db_path_guard));
        }

        eprintln!("MCP Server started for RSSD: {}", *db_path_guard);
        eprintln!("Protocol: JSON-RPC 2.0 over stdio");
        eprintln!("Waiting for MCP client requests...");
        eprintln!();
        drop(db_path_guard);

        // Start MCP server
        let mcp_server = self.clone().serve(stdio()).await.inspect_err(|e| {
            eprintln!("MCP server error: {}", e);
        })?;

        mcp_server.waiting().await?;

        Ok(())
    }

    async fn open_connection(&self) -> Result<Connection, McpError> {
        let db_path_guard = self.db_path.lock().await;
        Connection::open(db_path_guard.as_str())
            .context(format!("Failed to open database: {}", *db_path_guard))
            .map_err(|e| McpError::internal_error(e.to_string(), None))
    }
}

#[tool(tool_box)]
impl McpServer {
    /// Execute a SQL query against the RSSD (read-only, SELECT only)
    #[tool(description = "Execute a SQL query against the RSSD and return results. Only SELECT statements are allowed for security.")]
    async fn query_sql(
        &self,
        #[tool(param)]
        #[schemars(description = "SQL query to execute (SELECT statements only)")]
        sql: String,
        #[tool(param)]
        #[schemars(description = "Maximum rows to return (default: 100, max: 1000)")]
        limit: Option<u64>,
    ) -> Result<CallToolResult, McpError> {
        let conn = self.open_connection().await?;

        let limit_usize = limit.map(|l| l as usize);
        let result = execute_query_sql(&conn, &sql, limit_usize)
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;

        let result_str = serde_json::to_string_pretty(&result)
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;

        Ok(CallToolResult::success(vec![Content::text(result_str)]))
    }

    /// Get statistics and metadata for a specific table
    #[tool(description = "Get statistics and metadata for a specific table including row count and column information")]
    async fn get_table_stats(
        &self,
        #[tool(param)]
        #[schemars(description = "Name of the table to get statistics for")]
        table_name: String,
    ) -> Result<CallToolResult, McpError> {
        let conn = self.open_connection().await?;

        let result = get_table_stats(&conn, &table_name)
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;

        let result_str = serde_json::to_string_pretty(&result)
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;

        Ok(CallToolResult::success(vec![Content::text(result_str)]))
    }

    /// Get the complete RSSD schema including all tables and their structures
    #[tool(description = "Get the complete RSSD schema including all tables, columns, and metadata")]
    async fn get_schema(&self) -> Result<CallToolResult, McpError> {
        let conn = self.open_connection().await?;

        let result = get_schema_resource(&conn)
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;

        let result_str = serde_json::to_string_pretty(&result)
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;

        Ok(CallToolResult::success(vec![Content::text(result_str)]))
    }

    /// Get metadata for a specific table
    #[tool(description = "Get detailed metadata for a specific table including column definitions")]
    async fn get_table_metadata(
        &self,
        #[tool(param)]
        #[schemars(description = "Name of the table")]
        table_name: String,
    ) -> Result<CallToolResult, McpError> {
        let conn = self.open_connection().await?;

        let result = get_table_resource(&conn, &table_name)
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;

        let result_str = serde_json::to_string_pretty(&result)
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;

        Ok(CallToolResult::success(vec![Content::text(result_str)]))
    }

    /// Get sample rows from a table
    #[tool(description = "Get sample rows (first 10) from a table to understand the data format")]
    async fn get_table_sample(
        &self,
        #[tool(param)]
        #[schemars(description = "Name of the table")]
        table_name: String,
    ) -> Result<CallToolResult, McpError> {
        let conn = self.open_connection().await?;

        let result = get_sample_resource(&conn, &table_name)
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;

        let result_str = serde_json::to_string_pretty(&result)
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;

        Ok(CallToolResult::success(vec![Content::text(result_str)]))
    }

    /// Query ontology for information about a concept or class
    #[tool(description = "Search the ontology for a concept and get its definition, examples, and relationships")]
    async fn query_ontology(
        &self,
        #[tool(param)]
        #[schemars(description = "Name of the concept to search for (e.g., 'Evidence', 'Resource', 'SecurityEndpoint')")]
        concept: String,
    ) -> Result<CallToolResult, McpError> {
        let conn = self.open_connection().await?;

        let result = query_ontology_concept(&conn, &concept)
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;

        let result_str = serde_json::to_string_pretty(&result)
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;

        Ok(CallToolResult::success(vec![Content::text(result_str)]))
    }

    /// Explore relationships for a specific class in the ontology
    #[tool(description = "Find all relationships (properties) connected to a specific ontology class")]
    async fn explore_concept(
        &self,
        #[tool(param)]
        #[schemars(description = "Name of the class to explore (e.g., 'Resource', 'Asset', 'Evidence')")]
        class_name: String,
    ) -> Result<CallToolResult, McpError> {
        let conn = self.open_connection().await?;

        let result = explore_ontology_relationships(&conn, &class_name)
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;

        let result_str = serde_json::to_string_pretty(&result)
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;

        Ok(CallToolResult::success(vec![Content::text(result_str)]))
    }

    /// List all classes defined in the ontology
    #[tool(description = "Get a complete list of all ontology classes with their labels and descriptions")]
    async fn list_ontology(
        &self,
    ) -> Result<CallToolResult, McpError> {
        let conn = self.open_connection().await?;

        let result = list_ontology_classes(&conn)
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;

        let result_str = serde_json::to_string_pretty(&result)
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;

        Ok(CallToolResult::success(vec![Content::text(result_str)]))
    }
}

impl Default for McpServer {
    fn default() -> Self {
        Self::new("resource-surveillance.sqlite.db".to_string())
    }
}

#[tool(tool_box)]
impl ServerHandler for McpServer {
    fn get_info(&self) -> ServerInfo {
        ServerInfo {
            protocol_version: ProtocolVersion::V_2024_11_05,
            capabilities: ServerCapabilities::builder().enable_tools().build(),
            server_info: Implementation {
                name: "surveilr".to_string(),
                version: env!("CARGO_PKG_VERSION").to_string(),
            },
            instructions: Some(
                "MCP server for Resource Surveillance State Database (RSSD). \
                 Provides read-only SQL queries and schema access. \
                 Only SELECT SQL queries are allowed for security."
                    .to_string(),
            ),
        }
    }
}
