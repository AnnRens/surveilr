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
use super::tools::{execute_query_sql, get_table_stats, query_ontology_concept, explore_ontology_relationships, list_ontology_classes, list_tables, get_table_columns, get_schema_compact};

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
    #[tool(description = "Execute a SQL query against the RSSD and return results. Only SELECT statements are allowed for security. Default limit is 10 rows, max 50 rows.")]
    async fn query_sql(
        &self,
        #[tool(param)]
        #[schemars(description = "SQL query to execute (SELECT statements only)")]
        sql: String,
        #[tool(param)]
        #[schemars(description = "Maximum rows to return (default: 10, max: 50)")]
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
    #[tool(description = "Get the complete RSSD schema including all tables, columns, row counts, and metadata. Use get_schema_compact or list_tables/get_table_columns for lighter payloads with small LLMs.")]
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
    #[tool(description = "Get sample rows (first 3) from a table to understand the data format. Text fields are truncated to 200 characters.")]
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

    /// List all table names (optimized for text-to-SQL with small LLMs)
    #[tool(description = "Get a lightweight list of all table names. Use this first to discover available tables, then use get_table_columns for specific tables. Ideal for text-to-SQL workflows with small LLMs.")]
    async fn list_tables(&self) -> Result<CallToolResult, McpError> {
        let conn = self.open_connection().await?;

        let result = list_tables(&conn)
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;

        let result_str = serde_json::to_string_pretty(&result)
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;

        Ok(CallToolResult::success(vec![Content::text(result_str)]))
    }

    /// Get column names for a specific table (optimized for text-to-SQL with small LLMs)
    #[tool(description = "Get column names and types for a specific table. Use this after list_tables to understand the structure of relevant tables for SQL generation.")]
    async fn get_table_columns(
        &self,
        #[tool(param)]
        #[schemars(description = "Name of the table to get columns for")]
        table_name: String,
    ) -> Result<CallToolResult, McpError> {
        let conn = self.open_connection().await?;

        let result = get_table_columns(&conn, &table_name)
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;

        let result_str = serde_json::to_string_pretty(&result)
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;

        Ok(CallToolResult::success(vec![Content::text(result_str)]))
    }

    /// Get compact schema with all tables and columns (optimized for text-to-SQL with small LLMs)
    #[tool(description = "Get a compact schema with all tables and their columns, without metadata or row counts. More lightweight than get_schema. Use for text-to-SQL when you need an overview of the entire database structure.")]
    async fn get_schema_compact(&self) -> Result<CallToolResult, McpError> {
        let conn = self.open_connection().await?;

        let result = get_schema_compact(&conn)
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
                 Only SELECT SQL queries are allowed for security. \
                 For text-to-SQL with small LLMs: Use list_tables() to discover tables, \
                 then get_table_columns(table_name) for specific tables. \
                 For full schema: Use get_schema() (large) or get_schema_compact() (lighter). \
                 Text fields are truncated to 200 chars, queries return 10 rows by default."
                    .to_string(),
            ),
        }
    }
}
