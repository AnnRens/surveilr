# MCP Integration Usage

## Setup with Claude Desktop

### 1. Configure Claude Desktop

Edit `~/.config/Claude/claude_desktop_config.json`:

```json
{
  "mcpServers": {
    "surveilr": {
      "command": "/Users/macbook/Downloads/surveilr/target/release/surveilr",
      "args": ["mcp", "server", "-d", "/path/to/your/resource-surveillance.sqlite.db"]
    }
  }
}
```

### 2. Restart Claude Desktop

Quit and reopen Claude Desktop completely.

## Using It

Once connected, just chat with Claude naturally:

### Example 1: Explore your data

```
You: What's in my RSSD database?

Claude: [Calls get_schema tool]
Your database has 45 tables including uniform_resource, device,
orchestration_session, and more. You have 1,234 resources ingested.
```

### Example 2: Query specific data

```
You: Show me the 10 largest files

Claude: [Generates SQL: SELECT uri, size_bytes FROM uniform_resource
         ORDER BY size_bytes DESC LIMIT 10]
       [Calls query_sql tool]

Here are your 10 largest files:
1. archive.zip - 145 MB
2. video.mp4 - 89 MB
...
```

### Example 3: Filter and analyze

```
You: How many markdown files did I ingest last week?

Claude: [Generates SQL with date filters and nature='md']
       [Calls query_sql tool]

You ingested 47 markdown files last week.
```

### Example 4: Table inspection

```
You: What columns does the device table have?

Claude: [Calls get_table_metadata tool]

The device table has these columns:
- device_id (text, primary key)
- name (text)
- state (text)
- boundary (text)
...
```

## Manual Testing (Without Claude Desktop)

You can also test it manually:

```bash
# List what's available
./target/release/surveilr mcp list -d resource-surveillance.sqlite.db

# Start server and send JSON-RPC requests
./target/release/surveilr mcp server -d resource-surveillance.sqlite.db

# Paste these three lines:
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"test","version":"1.0"}}}
{"jsonrpc":"2.0","method":"notifications/initialized"}
{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"query_sql","arguments":{"sql":"SELECT COUNT(*) FROM device"}}}
```

## What Users Get

- **Natural language queries** - no SQL knowledge needed
- **Read-only access** - safe, can't modify data
- **Automatic schema discovery** - AI understands your database structure
- **Smart query generation** - AI writes optimized SQL
- **Formatted results** - easy to read answers

## Available Commands

### surveilr mcp server

Start MCP server for AI chat engines to query RSSD

```bash
surveilr mcp server [OPTIONS]

Options:
  -d, --state-db-fs-path <STATE_DB_FS_PATH>
          target SQLite database (RSSD)
          [env: SURVEILR_STATEDB_FS_PATH=]
          [default: resource-surveillance.sqlite.db]
```

### surveilr mcp list

List available MCP capabilities

```bash
surveilr mcp list [OPTIONS]

Options:
  -d, --state-db-fs-path <STATE_DB_FS_PATH>
          target SQLite database (RSSD)
          [env: SURVEILR_STATEDB_FS_PATH=]
          [default: resource-surveillance.sqlite.db]
```

## Tools Available to AI

1. **query_sql** - Execute SELECT queries (max 1000 rows)
2. **get_table_stats** - Table row counts and column info
3. **get_schema** - Complete database schema
4. **get_table_metadata** - Detailed table structure
5. **get_table_sample** - First 10 rows from tables

## Resources Exposed

- `rssd://schema` - Full database schema
- `rssd://tables/{table}` - Table metadata
- `rssd://sample/{table}` - Sample rows

## Security Features

- Only SELECT queries allowed (no INSERT/UPDATE/DELETE)
- Query length limited to 5000 characters
- Results capped at 1000 rows maximum
- All queries are read-only
