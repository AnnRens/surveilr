use anyhow::Result;
use chrono::Local;
use rusqlite::Connection;

use super::schema::get_database_schema;

pub fn generate_skill_md(conn: &Connection) -> Result<String> {
    let schema = get_database_schema(conn)?;

    // Count ontology tables/views
    let has_ontology = schema.tables.iter().any(|t|
        t.name.starts_with("ontology_") ||
        t.name.contains("ontology")
    );

    let table_count = schema.tables.len();

    let mut output = String::new();

    // YAML frontmatter
    output.push_str("---\n");
    output.push_str("name: surveilr-rssd\n");
    output.push_str("description: Query and explore Resource Surveillance State Database (RSSD) with SQL, schema introspection, and ontology navigation\n");
    output.push_str("---\n\n");

    // Header
    output.push_str("# surveilr RSSD Skills\n\n");
    output.push_str("This skill provides access to surveilr's Resource Surveillance State Database (RSSD) - a SQLite database containing ingested resources, metadata, and ontology mappings.\n\n");

    // Database overview
    output.push_str("## Database Overview\n\n");
    output.push_str(&format!("- **Total Tables/Views**: {}\n", table_count));
    output.push_str(&format!("- **Ontology Support**: {}\n", if has_ontology { "Yes" } else { "No" }));
    output.push_str("- **Query Language**: SQL (SQLite dialect)\n");
    output.push_str("- **Security**: Read-only SELECT queries via MCP\n\n");

    // Progressive command discovery
    output.push_str("## Command Discovery (Progressive Disclosure)\n\n");
    output.push_str("Instead of loading all schemas upfront, discover capabilities progressively:\n\n");
    output.push_str("```bash\n");
    output.push_str("# Top-level help\n");
    output.push_str("surveilr --help\n\n");
    output.push_str("# MCP-specific commands\n");
    output.push_str("surveilr mcp --help\n\n");
    output.push_str("# Start MCP server\n");
    output.push_str("surveilr mcp server -d <database-path>\n\n");
    output.push_str("# List available MCP resources and tools\n");
    output.push_str("surveilr mcp list -d <database-path>\n\n");
    output.push_str("# Generate this SKILL.md output\n");
    output.push_str("surveilr mcp skill -d <database-path>\n");
    output.push_str("```\n\n");

    // Key tables section
    output.push_str("## Key Database Tables\n\n");

    // Group tables by category
    let mut uniform_resource_tables: Vec<_> = schema.tables.iter()
        .filter(|t| t.name.starts_with("uniform_resource"))
        .collect();
    uniform_resource_tables.sort_by(|a, b| a.name.cmp(&b.name));

    let mut ontology_tables: Vec<_> = schema.tables.iter()
        .filter(|t| t.name.starts_with("ontology_") || t.name.contains("ontology"))
        .collect();
    ontology_tables.sort_by(|a, b| a.name.cmp(&b.name));

    let mut other_tables: Vec<_> = schema.tables.iter()
        .filter(|t| !t.name.starts_with("uniform_resource") &&
                    !t.name.starts_with("ontology_") &&
                    !t.name.contains("ontology"))
        .collect();
    other_tables.sort_by(|a, b| a.name.cmp(&b.name));

    // Uniform Resource tables
    if !uniform_resource_tables.is_empty() {
        output.push_str("### Uniform Resource Tables\n\n");
        output.push_str("Core tables for ingested resources:\n\n");
        for table in uniform_resource_tables.iter().take(10) {
            output.push_str(&format!("- **{}** ({} rows, {} columns)\n",
                table.name, table.row_count, table.columns.len()));
        }
        if uniform_resource_tables.len() > 10 {
            output.push_str(&format!("- ... and {} more tables\n", uniform_resource_tables.len() - 10));
        }
        output.push('\n');
    }

    // Ontology tables
    if !ontology_tables.is_empty() {
        output.push_str("### Ontology Tables\n\n");
        output.push_str("Semantic mappings and classifications:\n\n");
        for table in ontology_tables.iter().take(10) {
            output.push_str(&format!("- **{}** ({} rows, {} columns)\n",
                table.name, table.row_count, table.columns.len()));
        }
        if ontology_tables.len() > 10 {
            output.push_str(&format!("- ... and {} more tables\n", ontology_tables.len() - 10));
        }
        output.push('\n');
    }

    // Other tables
    if !other_tables.is_empty() {
        output.push_str("### Other Tables\n\n");
        // Show first 10 with full details
        for table in other_tables.iter().take(10) {
            output.push_str(&format!("- **{}** ({} rows, {} columns)\n",
                table.name, table.row_count, table.columns.len()));
        }
        // Show remaining tables (names only) to avoid dead ends
        if other_tables.len() > 10 {
            for table in other_tables.iter().skip(10) {
                output.push_str(&format!("- **{}**\n", table.name));
            }
        }
        output.push('\n');
    }

    // MCP Resources
    output.push_str("## Available MCP Resources\n\n");
    output.push_str("Resources provide read-only access to database metadata:\n\n");
    output.push_str("- **rssd://schema** - Complete database schema with all tables and columns\n");
    output.push_str("- **rssd://tables/{table_name}** - Metadata for a specific table\n");
    output.push_str("- **rssd://sample/{table_name}** - Sample rows (first 3) from a table\n\n");

    // MCP Tools
    output.push_str("## Available MCP Tools\n\n");
    output.push_str("Tools allow interactive querying and exploration:\n\n");

    output.push_str("### query_sql\n");
    output.push_str("Execute SELECT queries against the database.\n\n");
    output.push_str("**Parameters:**\n");
    output.push_str("- `sql` (required): SQL query to execute (SELECT only)\n");
    output.push_str("- `limit` (optional): Maximum rows to return (default: 10, max: 50)\n\n");
    output.push_str("**Example:**\n");
    output.push_str("```json\n");
    output.push_str("{\n");
    output.push_str("  \"sql\": \"SELECT * FROM uniform_resource WHERE uri LIKE '%.pdf%'\",\n");
    output.push_str("  \"limit\": 10\n");
    output.push_str("}\n");
    output.push_str("```\n\n");

    output.push_str("### get_table_stats\n");
    output.push_str("Get detailed statistics and metadata for a specific table.\n\n");
    output.push_str("**Parameters:**\n");
    output.push_str("- `table_name` (required): Name of the table\n\n");
    output.push_str("**Example:**\n");
    output.push_str("```json\n");
    output.push_str("{\n");
    output.push_str("  \"table_name\": \"uniform_resource\"\n");
    output.push_str("}\n");
    output.push_str("```\n\n");

    if has_ontology {
        output.push_str("### query_ontology_concept\n");
        output.push_str("Search for ontology concepts by name or URI.\n\n");
        output.push_str("**Parameters:**\n");
        output.push_str("- `concept_name` (required): Concept name or URI to search for\n\n");

        output.push_str("### explore_ontology_relationships\n");
        output.push_str("Explore relationships for a given ontology class.\n\n");
        output.push_str("**Parameters:**\n");
        output.push_str("- `class_name` (required): Class name to explore\n\n");

        output.push_str("### list_ontology_classes\n");
        output.push_str("List all available ontology classes.\n\n");
        output.push_str("**Parameters:** None\n\n");
    }

    output.push_str("### list_tables\n");
    output.push_str("List all tables and views (lightweight for text-to-SQL).\n\n");
    output.push_str("**Parameters:** None\n\n");

    output.push_str("### get_table_columns\n");
    output.push_str("Get column information for a specific table.\n\n");
    output.push_str("**Parameters:**\n");
    output.push_str("- `table_name` (required): Name of the table\n\n");

    output.push_str("### get_schema_compact\n");
    output.push_str("Get all tables with column names in a single compact JSON response.\n");
    output.push_str("Optimized for LLM context - use this instead of multiple get_table_columns calls when you need the full schema overview.\n\n");
    output.push_str("**Parameters:** None\n\n");

    // Usage patterns
    output.push_str("## Common Usage Patterns\n\n");

    output.push_str("### 1. Explore Database Structure\n");
    output.push_str("```\n");
    output.push_str("1. Use list_tables to see available tables\n");
    output.push_str("2. Use get_table_columns to understand table structure\n");
    output.push_str("3. Use get_table_stats for detailed metadata\n");
    output.push_str("```\n\n");

    output.push_str("### 2. Query Data\n");
    output.push_str("```\n");
    output.push_str("1. Use rssd://sample/{table} to see example data\n");
    output.push_str("2. Craft SQL query based on structure\n");
    output.push_str("3. Execute with query_sql tool\n");
    output.push_str("```\n\n");

    if has_ontology {
        output.push_str("### 3. Navigate Ontology\n");
        output.push_str("```\n");
        output.push_str("1. Use list_ontology_classes to see available concepts\n");
        output.push_str("2. Use query_ontology_concept to search for specific terms\n");
        output.push_str("3. Use explore_ontology_relationships to understand connections\n");
        output.push_str("```\n\n");
    }

    // Token efficiency note
    output.push_str("## Token Efficiency\n\n");
    output.push_str("This SKILL.md file provides a high-level overview without loading full schemas:\n\n");
    output.push_str(&format!("- **This file**: ~{} tokens (estimated)\n", output.len() / 4));
    output.push_str("- **Full MCP schemas**: Would be significantly larger\n");
    output.push_str("- **Discovery pattern**: Use progressive `--help` and MCP tools to explore on-demand\n\n");

    // Footer
    output.push_str("## Getting Started\n\n");
    output.push_str("1. Start the MCP server: `surveilr mcp server -d <your-database.db>`\n");
    output.push_str("2. Connect your AI coding assistant to the server\n");
    output.push_str("3. Use the tools above to query and explore the database\n");
    output.push_str("4. Discover more capabilities with `surveilr --help`\n\n");

    output.push_str("---\n\n");

    // Add timestamp
    let now = Local::now();
    output.push_str(&format!("*Generated by surveilr MCP skill.md command on {}*\n", now.format("%Y-%m-%d %H:%M:%S")));
    output.push_str("*Re-run `surveilr mcp skill -d <database>` to refresh statistics*\n");

    Ok(output)
}
