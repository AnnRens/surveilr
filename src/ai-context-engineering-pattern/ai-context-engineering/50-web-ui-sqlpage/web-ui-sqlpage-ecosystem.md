---
title: "Web UI: SQLPage Ecosystem - SQL-Driven Web Interface for Resource Surveillance"
audience: ["Software Engineer", "DevOps Engineer", "System Administrator", "Web Developer", "Database Administrator"]
domain: ["Web Development", "Database", "Analytics", "Reporting", "Operations"]
expertise_level: "Technical"
document_type: "technical_use_case"
retrieval_priority: high
version: "v1.0"
---

## Purpose

The SQLPage Web UI ecosystem provides a powerful SQL-driven web interface for Resource Surveillance State Database (RSSD) that enables users to explore, analyze, and manage surveillance data through a modern web application. Built on the SQLPage framework, it transforms SQL queries directly into interactive web pages, providing real-time access to all Surveilr data through a comprehensive console interface.

This ecosystem bridges the gap between complex surveillance data and user-friendly visualization, enabling stakeholders from executives to technical users to access and analyze resource surveillance intelligence through an intuitive web interface.

## Core Web UI Intelligence Concepts

### SQLPage-Driven Architecture
The web UI uses an innovative **SQL-first approach** where:
- **SQL queries become web pages** through the SQLPage framework
- **Database-driven content** ensures real-time data access without caching
- **Component-based UI** built entirely through SQL SELECT statements
- **Navigation hierarchy** stored in database tables for dynamic menus
- **Authentication integration** with OIDC/SSO for enterprise security

### Key Design Principles
- **Zero traditional web development** - everything built with SQL
- **Real-time data access** - queries execute directly against live RSSD
- **Modular component system** - breadcrumbs, tables, charts, forms through SQL
- **Responsive design** - mobile-friendly interface through Bootstrap components
- **Enterprise authentication** - OIDC/SSO integration for secure access

## Schema Entities

### sqlpage_files - Web Page Content Storage

**Purpose**: Central repository where all web pages are stored as SQL content that SQLPage executes to generate dynamic web interfaces.

```sql
CREATE TABLE IF NOT EXISTS "sqlpage_files" (
    "path" VARCHAR PRIMARY KEY NOT NULL,
    "contents" TEXT NOT NULL,
    "last_modified" TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP
);
```

**Key Features**:
- **Path-Based Routing**: File path determines URL structure (e.g., `console/index.sql` → `/console/index.sql`)
- **SQL Content**: Contents field contains SQL queries that generate web components
- **Timestamp Tracking**: Last-modified timestamp enables SQLPage to detect content changes
- **Dynamic Generation**: Content can be auto-generated from database schema

**Content Structure**:
Each SQL file typically follows this pattern:
```sql
-- Load shell/navigation
SELECT 'dynamic' AS component, sqlpage.run_sql('shell/shell.sql') AS properties;

-- Add breadcrumb navigation
SELECT 'breadcrumb' AS component;
SELECT 'Home' as title, '/' AS link;
SELECT 'Console' as title, '/console' AS link;

-- Page title
SELECT 'title' AS component, 'Page Title' as contents;

-- Main content (tables, lists, forms, etc.)
SELECT 'table' AS component,
       TRUE AS sort,
       TRUE AS search;
SELECT * FROM uniform_resource LIMIT 50;
```

### sqlpage_aide_navigation - Hierarchical Navigation System

**Purpose**: Database-driven navigation system that provides hierarchical menu structure and breadcrumb generation for the web interface.

```sql
CREATE TABLE IF NOT EXISTS sqlpage_aide_navigation (
    path TEXT NOT NULL,                  -- unique identifier within namespace
    caption TEXT NOT NULL,               -- human-friendly menu name
    namespace TEXT NOT NULL,             -- navigation tree namespace
    parent_path TEXT,                    -- parent for hierarchy
    sibling_order INTEGER,               -- ordering within parent
    url TEXT,                           -- actual link (if different from path)
    title TEXT,                         -- full title for pages
    abbreviated_caption TEXT,            -- short form for breadcrumbs
    description TEXT,                    -- explanation text
    elaboration TEXT,                    -- JSON attributes
    CONSTRAINT unq_ns_path UNIQUE (namespace, parent_path, path)
);
```

**Key Features**:
- **Hierarchical Structure**: Parent-child relationships enable nested menus
- **Multiple Namespaces**: Support for different navigation trees
- **Ordering Control**: Sibling order determines menu sequence
- **Breadcrumb Support**: Abbreviated captions for compact navigation
- **URL Flexibility**: Separate URL field allows redirects and external links

**Navigation Hierarchy Example**:
```
Home (index.sql)
└── RSSD Console (console/index.sql)
    ├── Information Schema (console/info-schema/index.sql)
    ├── Code Notebooks (console/notebooks/index.sql)
    ├── SQLPage Files (console/sqlpage-files/index.sql)
    ├── SQLPage Navigation (console/sqlpage-nav/index.sql)
    ├── Statistics (console/statistics/index.sql)
    ├── Migrations (console/migrations/index.sql)
    └── About (console/about.sql)
```

## Core Web UI Components

### Shell and Layout System

**Shell Configuration** (`shell/shell.json`):
```json
{
  "component": "shell",
  "title": "Resource Surveillance State Database (RSSD)",
  "icon": "",
  "favicon": "https://www.surveilr.com/assets/brand/favicon.ico",
  "image": "https://www.surveilr.com/assets/brand/surveilr-icon.png",
  "layout": "fluid",
  "fixed_top_menu": true,
  "link": "index.sql",
  "menu_item": [
    {
      "link": "index.sql",
      "title": "Home"
    }
  ],
  "javascript": [
    "https://cdn.jsdelivr.net/gh/highlightjs/cdn-release@11/build/highlight.min.js",
    "https://cdn.jsdelivr.net/gh/highlightjs/cdn-release@11/build/languages/sql.min.js"
  ],
  "footer": "Resource Surveillance Web UI"
}
```

### Page Component Types

#### Data Display Components
```sql
-- Table component with pagination and search
SELECT 'table' AS component,
       TRUE AS sort,
       TRUE AS search,
       TRUE AS hover,
       TRUE AS striped_rows,
       TRUE AS small;
SELECT * FROM uniform_resource LIMIT 50;

-- List component for navigation
SELECT 'list' AS component;
SELECT caption as title, 
       COALESCE(url, path) as link, 
       description
FROM sqlpage_aide_navigation
WHERE namespace = 'prime' AND parent_path = 'index.sql'
ORDER BY sibling_order;
```

#### Navigation Components
```sql
-- Breadcrumb navigation with recursive hierarchy
SELECT 'breadcrumb' as component;
WITH RECURSIVE breadcrumbs AS (
    SELECT
        COALESCE(abbreviated_caption, caption) AS title,
        COALESCE(url, path) AS link,
        parent_path, 0 AS level,
        namespace
    FROM sqlpage_aide_navigation
    WHERE namespace = 'prime' AND path = 'console/index.sql'
    UNION ALL
    SELECT
        COALESCE(nav.abbreviated_caption, nav.caption) AS title,
        COALESCE(nav.url, nav.path) AS link,
        nav.parent_path, b.level + 1, nav.namespace
    FROM sqlpage_aide_navigation nav
    INNER JOIN breadcrumbs b ON nav.namespace = b.namespace AND nav.path = b.parent_path
)
SELECT title,      
       sqlpage.environment_variable('SQLPAGE_SITE_PREFIX') || '/' || link as link        
FROM breadcrumbs ORDER BY level DESC;
```

### Auto-Generated Content System

The web UI includes an intelligent content generation system that automatically creates pages for all database tables and views:

```sql
-- Auto-generate table/view content pages
INSERT OR REPLACE INTO sqlpage_files (path, contents)
SELECT
    'console/content/' || tabular_nature || '/' || tabular_name || '.auto.sql',
    'SELECT ''dynamic'' AS component, sqlpage.run_sql(''shell/shell.sql'') AS properties;

      SELECT ''breadcrumb'' AS component;
      SELECT ''Home'' as title, sqlpage.environment_variable(''SQLPAGE_SITE_PREFIX'') || ''/'' AS link;
      SELECT ''Console'' as title, sqlpage.environment_variable(''SQLPAGE_SITE_PREFIX'') || ''/console'' AS link;
      SELECT ''Content'' as title, sqlpage.environment_variable(''SQLPAGE_SITE_PREFIX'') || ''/console/content'' AS link;
      SELECT ''' || tabular_name  || ' ' || tabular_nature || ''' as title, ''#'' AS link;

      SELECT ''title'' AS component, ''' || tabular_name || ' (' || tabular_nature || ') Content'' as contents;

      SET total_rows = (SELECT COUNT(*) FROM ' || tabular_name || ');
      SET limit = COALESCE($limit, 50);
      SET offset = COALESCE($offset, 0);
      SET total_pages = ($total_rows + $limit - 1) / $limit;
      SET current_page = ($offset / $limit) + 1;

      SELECT ''table'' AS component,
            TRUE AS sort,
            TRUE AS search,
            TRUE AS hover,
            TRUE AS striped_rows,
            TRUE AS small;
    SELECT * FROM ' || tabular_name || '
    LIMIT $limit
    OFFSET $offset;

    SELECT ''text'' AS component,
        (SELECT CASE WHEN $current_page > 1 THEN ''[Previous](?limit='' || $limit || ''&offset='' || ($offset - $limit) || '')'' ELSE '''' END) || '' '' ||
        ''(Page '' || $current_page || '' of '' || $total_pages || '') '' ||
        (SELECT CASE WHEN $current_page < $total_pages THEN ''[Next](?limit='' || $limit || ''&offset='' || ($offset + $limit) || '')'' ELSE '''' END)
        AS contents_md;'
FROM console_content_tabular;
```

## Information Schema Integration

### Database Schema Exploration Views

The web UI provides comprehensive schema exploration through specialized views:

```sql
-- Table information with web UI links
CREATE VIEW console_information_schema_table AS
SELECT
    tbl.name AS table_name,
    col.name AS column_name,
    col.type AS data_type,
    CASE WHEN col.pk = 1 THEN 'Yes' ELSE 'No' END AS is_primary_key,
    CASE WHEN col."notnull" = 1 THEN 'Yes' ELSE 'No' END AS is_not_null,
    col.dflt_value AS default_value,
    'console/info-schema/table.sql?name=' || tbl.name || '&stats=yes' as info_schema_web_ui_path,
    '[' || tbl.name || ' (table) Schema](console/info-schema/table.sql?name=' || tbl.name || '&stats=yes)' as info_schema_link_full_md,
    'console/content/table/' || tbl.name || '.sql?stats=yes' as content_web_ui_path,
    '[' || tbl.name || ' (table) Content](console/content/table/' || tbl.name || '.sql?stats=yes)' as content_web_ui_link_full_md,
    tbl.sql as sql_ddl
FROM sqlite_master tbl
JOIN pragma_table_info(tbl.name) col
WHERE tbl.type = 'table' AND tbl.name NOT LIKE 'sqlite_%';
```

### Statistics and Analytics Integration

```sql
-- RSSD statistics overview
CREATE VIEW rssd_statistics_overview AS
SELECT 
    'Device Count' as metric_name,
    COUNT(*) as metric_value,
    'Total number of surveillance devices' as description
FROM device
UNION ALL
SELECT 
    'Uniform Resources',
    COUNT(*),
    'Total number of ingested resources'
FROM uniform_resource
UNION ALL
SELECT 
    'Ingestion Sessions',
    COUNT(*),
    'Total number of ingestion sessions'
FROM ur_ingest_session;
```

## Command Line Integration

### Starting the Web UI

**Basic Web UI Launch**:
```bash
# Start web UI on default port (9000)
surveilr web-ui

# Start on specific port
surveilr web-ui --port 8080

# Start with auto-open browser
surveilr web-ui --open

# Start with custom database
SURVEILR_STATEDB_FS_PATH="custom.db" surveilr web-ui
```

**OIDC/SSO Authentication**:
```bash
# With command line arguments
surveilr web-ui \
  --oidc-issuer-url "https://your-oidc-provider.com" \
  --oidc-client-id "your-client-id" \
  --oidc-client-secret "your-client-secret" \
  --open

# With environment variables
export SURVEILR_OIDC_ISSUER_URL="https://your-oidc-provider.com"
export SURVEILR_OIDC_CLIENT_ID="your-client-id"
export SURVEILR_OIDC_CLIENT_SECRET="your-client-secret"
surveilr web-ui --open
```

### Legacy SQLPage Command
```bash
# Legacy command (still supported)
surveilr sql-page -p 5556
```

## Web UI Architecture

### URL Routing and Navigation

**URL Structure**:
- `/` - Home page (index.sql)
- `/console/` - Main console dashboard
- `/console/info-schema/` - Database schema exploration
- `/console/content/table/{table_name}.sql` - Table content viewer
- `/console/content/view/{view_name}.sql` - View content viewer
- `/console/notebooks/` - Code notebooks interface
- `/console/sqlpage-files/` - SQLPage file management
- `/console/statistics/` - Analytics and statistics

**Dynamic Routing**:
```sql
-- Redirect handling for table content
SELECT 'redirect' AS component,
       sqlpage.environment_variable('SQLPAGE_SITE_PREFIX') || 
       '/console/content/table/' || $table_name || '.auto.sql' AS link 
WHERE $stats IS NULL;
```

### Security and Authentication

**OIDC Integration**:
- Enterprise single sign-on support
- Configurable identity providers
- Secure token handling
- Session management

**Access Control**:
- Database-level permissions through RSSD
- Role-based access through organization tables
- Audit trail integration

## Business Intelligence Features

### Executive Dashboards

```sql
-- Executive summary dashboard
SELECT 'card' as component, 3 as columns;
SELECT 
    'Surveillance Coverage' as title,
    COUNT(DISTINCT device_id) || ' Devices' as value,
    'primary' as color
FROM uniform_resource;

SELECT 
    'Content Intelligence' as title,
    COUNT(*) || ' Resources' as value,
    'success' as color
FROM uniform_resource;

SELECT 
    'Processing Sessions' as title,
    COUNT(*) || ' Sessions' as value,
    'info' as color
FROM ur_ingest_session;
```

### Analytics and Reporting

```sql
-- Content type distribution chart
SELECT 'chart' as component, 'pie' as type;
SELECT 
    nature as name,
    COUNT(*) as value
FROM uniform_resource
WHERE nature IS NOT NULL
GROUP BY nature
ORDER BY COUNT(*) DESC;
```

### Real-Time Monitoring

```sql
-- Recent activity feed
SELECT 'timeline' as component;
SELECT 
    'File Ingested' as title,
    uri as description,
    created_at as date,
    'file' as icon
FROM uniform_resource
WHERE created_at >= datetime('now', '-24 hours')
ORDER BY created_at DESC
LIMIT 20;
```

## Content Management

### SQLPage File Management

**Updating Content**:
```sql
-- Add new page
INSERT INTO sqlpage_files (path, contents) 
VALUES ('custom/analytics.sql', 
        'SELECT ''title'' AS component, ''Custom Analytics'' as contents;
         SELECT ''table'' AS component;
         SELECT * FROM custom_analytics_view;');

-- Update existing page
UPDATE sqlpage_files 
SET contents = 'SELECT ''title'' AS component, ''Updated Content'' as contents;',
    last_modified = CURRENT_TIMESTAMP
WHERE path = 'custom/analytics.sql';
```

**Navigation Updates**:
```sql
-- Add navigation entry
INSERT INTO sqlpage_aide_navigation 
(namespace, parent_path, sibling_order, path, caption, description)
VALUES ('prime', 'console/index.sql', 10, 'custom/analytics.sql', 
        'Custom Analytics', 'Custom analytics dashboard');
```

### Auto-Generation System

The web UI automatically generates content pages for all database objects:

**Triggered Generation**:
```sql
-- Execute the auto-generation notebook cell
SELECT * FROM code_notebook_cell 
WHERE cell_name = 'auto_generate_console_content_tabular_sqlpage_files';
```

**Manual Regeneration**:
```bash
# Trigger regeneration through notebook execution
surveilr orchestrate notebooks \
  -n "Web UI" \
  -c "auto_generate_console_content_tabular_sqlpage_files"
```

## Integration Patterns

### Notebook Integration

```sql
-- Execute notebook cells from web UI
SELECT 'form' as component;
SELECT 'Execute Notebook Cell' as title,
       'notebook/execute' as action,
       'POST' as method;
SELECT 'notebook_name' as name, 'text' as type, 'Notebook Name' as label;
SELECT 'cell_name' as name, 'text' as type, 'Cell Name' as label;
SELECT 'Execute' as label, 'submit' as type;
```

### Orchestration Monitoring

```sql
-- Monitor orchestration sessions
SELECT 'table' as component;
SELECT 
    os.orchestration_session_id,
    on.nature,
    os.orch_started_at,
    os.orch_finished_at,
    CASE 
        WHEN os.orch_finished_at IS NOT NULL THEN 'Completed'
        ELSE 'Running'
    END as status
FROM orchestration_session os
JOIN orchestration_nature on ON os.orchestration_nature_id = on.orchestration_nature_id
ORDER BY os.orch_started_at DESC
LIMIT 50;
```

### Organization Integration

```sql
-- Multi-tenant data views
SELECT 'table' as component;
SELECT 
    p.party_name,
    COUNT(DISTINCT ur.uniform_resource_id) as resource_count,
    COUNT(DISTINCT d.device_id) as device_count
FROM party p
LEFT JOIN device d ON p.party_id = d.device_id  -- Simplified relationship
LEFT JOIN uniform_resource ur ON d.device_id = ur.device_id
GROUP BY p.party_id, p.party_name
ORDER BY resource_count DESC;
```

## Performance Optimization

### Database Optimization

```sql
-- Indexes for web UI performance
CREATE INDEX IF NOT EXISTS idx_sqlpage_files_path ON sqlpage_files(path);
CREATE INDEX IF NOT EXISTS idx_sqlpage_navigation_namespace_parent ON sqlpage_aide_navigation(namespace, parent_path);
CREATE INDEX IF NOT EXISTS idx_uniform_resource_created ON uniform_resource(created_at);
CREATE INDEX IF NOT EXISTS idx_ur_ingest_session_started ON ur_ingest_session(ingest_started_at);
```

### Content Caching

```sql
-- Cache-friendly views for heavy queries
CREATE VIEW web_ui_summary_stats AS
SELECT 
    (SELECT COUNT(*) FROM device) as device_count,
    (SELECT COUNT(*) FROM uniform_resource) as resource_count,
    (SELECT COUNT(*) FROM ur_ingest_session) as session_count,
    (SELECT MAX(created_at) FROM uniform_resource) as last_update;
```

### Pagination Implementation

```sql
-- Standard pagination pattern
SET total_rows = (SELECT COUNT(*) FROM uniform_resource);
SET limit = COALESCE($limit, 50);
SET offset = COALESCE($offset, 0);
SET total_pages = ($total_rows + $limit - 1) / $limit;
SET current_page = ($offset / $limit) + 1;

SELECT * FROM uniform_resource
ORDER BY created_at DESC
LIMIT $limit
OFFSET $offset;
```

## Customization and Extension

### Custom Components

```sql
-- Custom analytics component
SELECT 'card' as component, 4 as columns;
SELECT 
    'Processing Success Rate' as title,
    ROUND(
        COUNT(CASE WHEN orch_finished_at IS NOT NULL THEN 1 END) * 100.0 / 
        COUNT(*), 2
    ) || '%' as value,
    CASE 
        WHEN ROUND(COUNT(CASE WHEN orch_finished_at IS NOT NULL THEN 1 END) * 100.0 / COUNT(*), 2) >= 95 
        THEN 'success'
        WHEN ROUND(COUNT(CASE WHEN orch_finished_at IS NOT NULL THEN 1 END) * 100.0 / COUNT(*), 2) >= 85 
        THEN 'warning'
        ELSE 'danger'
    END as color
FROM orchestration_session
WHERE orch_started_at >= datetime('now', '-24 hours');
```

### Theme Customization

```sql
-- Custom CSS injection
SELECT 'dynamic' AS component, 
       sqlpage.run_sql('shell/shell.sql') AS properties;

-- Custom styling
SELECT 'text' AS component, 
       '<style>
         .custom-header { background: linear-gradient(135deg, #667eea 0%, #764ba2 100%); }
         .metric-card { border-left: 4px solid #007bff; }
       </style>' as contents;
```

## AI Questions This Document Should Answer

- How does the SQLPage web UI enable SQL-driven web interface development for Surveilr?
- What navigation and routing capabilities exist through the database-driven menu system?
- How are web pages automatically generated from database schema and content?
- What authentication and security features are available for enterprise deployment?
- How does the web UI integrate with Surveilr's core ecosystems (orchestration, notebooks, organization)?
- What customization and extension capabilities exist for building custom dashboards?
- How does the component system enable rich data visualization through SQL queries?
- What performance optimization strategies exist for large-scale RSSD deployments?
- How can the web UI be used for real-time monitoring and business intelligence?
- What maintenance and content management workflows exist for SQLPage files?