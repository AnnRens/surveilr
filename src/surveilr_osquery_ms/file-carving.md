# User Guide: File Carving with the osquery Management Server

## Introduction

File carving is a powerful feature that allows you to securely retrieve files from your endpoints without needing direct access to them. With file carving, you can collect log files, configuration files, or any other files needed for analysis, troubleshooting, or security investigations. This guide will walk you through setting up and using file carving, with easy-to-follow instructions for each step.

## What is File Carving?

File carving lets you:
- Request specific files from remote computers (endpoints)
- Automatically transfer these files to your management server
- Extract and analyze the contents of these files
- Store files in a searchable database for later use

Think of it like being able to ask any of your managed computers to share a specific file with you, without needing to physically access that computer or set up file sharing.

## Setting Up the oSquery Management Server

Before you can use file carving, you need to set up the osquery Management Server. This is the central hub that will manage all your endpoints and handle file carving operations.

### Step 1: Getting the Server Ready

First, you'll need a server with TLS certificates and an enrollment secret. The enrollment secret is like a password that endpoints will use to connect to your server. Please [read here](./readme.md#1-start-the-server) to see how to start your server.

## Making Your First File Carve Request

Once your server and endpoints are set up, you can start requesting files from your endpoints.

### Option 1: Using the Command Line (Simplest Method)

The easiest way to request a file is through the command line:

#### Request a file from a specific node:

```bash
surveilr osquery-ms request-carve --node-key NODE_KEY --request-carve-path /path/to/file
```

You need to replace:
- `NODE_KEY` with the actual node key of the endpoint (you can find this in your server logs when the node enrolls)
- `/path/to/file` with the actual path to the file you want (like `/var/log/syslog`)

#### Request a file from all your nodes:

If you want to get the same file from all your managed computers:

```bash
surveilr osquery-ms request-carve --request-carve-path /path/to/file
```

#### Request multiple files at once:

You can ask for multiple files in a single command:

```bash
surveilr osquery-ms request-carve --node-key NODE_KEY --request-carve-path /etc/hosts --request-carve-path /etc/passwd
```

This will request both `/etc/hosts` and `/etc/passwd` from the specified endpoint.

### Option 2: Request Files at Server Startup

You can also set up file carving when you start the server:

```bash
surveilr osquery-ms --request-carve-path /path/to/file --cert cert.pem --key key.pem
```

This will automatically request the specified file from each endpoint as it connects to your server.

### Option 3: Automated Recurring File Carving

For more advanced usage, you can set up automated file carving that happens on a schedule. This is done by creating what we call a "notebook cell" with a special name: `osQuery MS File Carve`.

To create an automated file carving job:

1. Connect to your database and run this SQL command (replacing the placeholders with your actual values):

```sql
INSERT INTO code_notebook_cell (
    notebook_kernel_id,
    code_notebook_cell_id,
    notebook_name,
    cell_name,
    interpretable_code,
    interpretable_code_hash,
    cell_governance
) VALUES (
    'SQL',
    ulid(),  -- This generates a unique ID
    'osQuery MS File Carve',
    '/var/log/auth.log',  -- This is the path to the file you want
    '',  -- Leave this empty for simple carving
    '',  -- Leave this empty too
    '{"osquery-ms-interval":3600,"targets":["linux"],"postProcessCarved":"capturable-executable","persistCarvedAsUR":true}'
);
```

The most important part is the `cell_governance` field, which controls:
- `osquery-ms-interval`: How often to request the file (in seconds) - 3600 means once per hour
- `targets`: Which types of computers to request from (`linux`, `macos`, or `windows`)
- `postProcessCarved`: How to process the file after carving (more on this later)
- `persistCarvedAsUR`: Whether to store the file in the database (usually set to `true`)

## Checking the Status of Your File Carves

After you've requested files, you'll want to check if they've been successfully transferred to your server.

### Using the List-Carves Command

To see all your file carving operations:

```bash
surveilr osquery-ms list-carves
```

This will show you information about each carve, including:
- The ID and session ID
- Which endpoint (node) it's from
- The size and transfer progress
- The status (STARTING, IN_PROGRESS, COMPLETED)
- The path where the carved file is stored
- When the carve started and completed

### Filtering by Status

To see only carves in a specific state:

```bash
surveilr osquery-ms list-carves --status COMPLETED
```

This shows only completed carves. You can also use `--status STARTING` or `--status IN_PROGRESS`.

## Making File Carves Happen Faster

Sometimes you need files quickly. You can speed up the process by making endpoints check in more frequently:

```bash
surveilr osquery-ms accelerate --node-key NODE_KEY --seconds 10
```

This makes the specified endpoint check in every 10 seconds until you return it to normal:

```bash
surveilr osquery-ms accelerate --node-key NODE_KEY
```

(Omitting the `--seconds` parameter clears the acceleration)

## What Happens to Carved Files

When a file is successfully carved:

1. The file is received and reassembled on your server
2. If it's a compressed archive (like a .tar or .zst file), it's automatically extracted
3. All extracted files are stored in a directory under `[carved_content_home]/[node_key]/`
4. Information about the files is recorded in your database
5. If configured, the files are also stored directly in the database for easy querying
6. If you've set up post-processing, that's applied to the files

### Where Files Are Stored

By default, carved files are stored at:
```
/tmp/surveilr-osquery-ms-carved/node/[node_key]/
```

You can change this location when starting the server with the `--carved-content-home` parameter.

### Accessing Files in the Database

Carved files are tracked in the database in these tables:

1. `surveilr_osquery_ms_carve`: Contains information about the carving operation
2. `surveilr_osquery_ms_carved_extracted_file`: Lists all files extracted from archives
3. `uniform_resource`: Contains the actual file contents (if `persistCarvedAsUR` is `true`)

To query these tables, you can use SQL. For example:

```sql
-- See all completed carves
SELECT * FROM surveilr_osquery_ms_carve WHERE status = 'COMPLETED';

-- See all extracted files
SELECT * FROM surveilr_osquery_ms_carved_extracted_file;

-- Find files with a specific path pattern
SELECT * FROM uniform_resource WHERE uri LIKE '/var/log/%';
```

## Processing Carved Files Automatically

One of the most powerful features is the ability to automatically process files after they're carved. This is controlled by the `postProcessCarved` setting in the notebook cell.

### Option 1: SQL Processing (`sqlite`)

You can run SQL commands on the carved file metadata. This is useful for adding the file information to other tables or performing analysis.

Example notebook cell:

```sql
INSERT INTO code_notebook_cell (
    notebook_kernel_id,
    code_notebook_cell_id,
    notebook_name,
    cell_name,
    interpretable_code,
    interpretable_code_hash,
    cell_governance
) VALUES (
    'SQL',
    ulid(),
    'osQuery MS File Carve',
    '/var/log/auth.log',
    'INSERT INTO my_log_analysis (log_path, carve_time) VALUES ("/var/log/auth.log", CURRENT_TIMESTAMP)',
    '',
    '{"osquery-ms-interval":3600,"targets":["linux"],"postProcessCarved":"sqlite","persistCarvedAsUR":true}'
);
```

The SQL in the `interpretable_code` field will run after the file is carved.

### Option 2: Custom Processing Script (`capturable-executable`)

This is the most powerful option. It runs a script against each extracted file, allowing you to parse logs, extract information, or transform the file contents.

Example notebook cell for analyzing a log file:

```sql
INSERT INTO code_notebook_cell (
    notebook_kernel_id,
    code_notebook_cell_id,
    notebook_name,
    cell_name,
    interpretable_code,
    interpretable_code_hash,
    cell_governance
) VALUES (
    'SQL',
    ulid(),
    'osQuery MS File Carve',
    '/var/log/auth.log',
    '-- Count login failures in auth.log
SELECT COUNT(*) as failed_logins 
FROM ingest_content() 
WHERE content LIKE "%Failed password%"',
    '',
    '{"osquery-ms-interval":3600,"targets":["linux"],"postProcessCarved":"capturable-executable","persistCarvedAsUR":true}'
);
```

The script in `interpretable_code` can access the file contents and perform analysis. The script runs once for each extracted file.

Instead of manually editing SQL files or entering SQL commands directly, you can use pre-built patterns to quickly set up file carving and queries. Please check out the pattern definitions [here](https://github.com/surveilr/www.surveilr.com/blob/main/lib/pattern/osquery-ms/carver.sql.ts).

### Loading File Carving Definitions

To easily load file carving definitions into your database:

```bash
surveilr shell https://surveilr.com/lib/pattern/osquery-ms/carver.sql.ts
```

This single command loads predefined file carving configurations, saving you from having to manually create SQL statements. This is especially useful when you're first setting up your system or want to use standard carving configurations.

## File Carving Command Line Arguments

When starting the osquery Management Server, you can customize the file carving behavior using these specific command line arguments:

### Basic Carving Arguments

- `--request-carve-path <path>`: Specifies a file or directory to carve from all nodes as they enroll. Can be specified multiple times for multiple paths.
  ```bash
  surveilr osquery-ms --request-carve-path /etc/passwd --request-carve-path /var/log/syslog
  ```

- `--carved-content-home <directory>`: Sets the base directory where carved files will be stored. 
  ```bash
  surveilr osquery-ms --carved-content-home /opt/carved-files
  ```
  Default is `/tmp/surveilr-osquery-ms-carved/node/`

- `--carved-post-process-cap-exec-home <directory>`: Sets the directory where post-processing executable outputs will be stored.
  ```bash
  surveilr osquery-ms --carved-post-process-cap-exec-home /opt/carve-processing
  ```
  Default is `/tmp/surveilr-osquery-ms-carved/cap-exec/`

### Size and Performance Arguments

- `--carve-max-size <bytes>`: Sets the maximum allowed size in bytes for carved files. 
  ```bash
  surveilr osquery-ms --carve-max-size 209715200  # Allow files up to 200MB
  ```
  Default is 104857600 (100MB)

- `--carve-max-blocks <number>`: Sets the maximum number of blocks per carved file. 
  ```bash
  surveilr osquery-ms --carve-max-blocks 20000  # Allow up to 20,000 blocks
  ```
  Default is 10000

### Example with Multiple Carving Arguments

Here's an example that combines several carving-related arguments:

```bash
surveilr osquery-ms --cert ./cert.pem --key ./key.pem \
  --carved-content-home /opt/osquery-carves \
  --carve-max-size 209715200 \
  --carve-max-blocks 20000 \
  --request-carve-path /etc/hosts \
  --request-carve-path /var/log/auth.log
```

This command:
- Starts the osquery Management Server with the specified TLS certificates
- Sets the carved file storage directory to `/opt/osquery-carves`
- Allows carved files up to 200MB in size
- Increases the maximum block count to 20,000
- Requests two files (`/etc/hosts` and `/var/log/auth.log`) from all nodes as they enroll
