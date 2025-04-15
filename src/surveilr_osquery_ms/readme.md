# Setting Up an Osquery Management Server with `surveilr`
Setting up an Osquery management server using `surveilr` is a streamlined process that enables secure and efficient monitoring of your infrastructure. This guide provides a comprehensive walkthrough, complete with detailed explanations and references to the Osquery Remote API documentation to help you understand each step thoroughly.

## Prerequisites
Before you begin, ensure you have the following:

1. `surveilr` Installed: `surveilr` acts as the management layer for Osquery, facilitating communication between the server and client nodes.
2. TLS Certificates: A valid TLS certificate (`cert.pem`) and private key (`key.pem`) for securing communications.
3. Enrollment Secret Key: A secret key used for enrolling nodes into the management server.

## Environment Configuration
To securely enroll nodes, `surveilr` requires an enrollment secret key. You can set this secret key using the environment variable `SURVEILR_OSQUERY_MS_ENROLL_SECRET`. This key ensures that only authorized nodes can join your management server.
```bash
export SURVEILR_OSQUERY_MS_ENROLL_SECRET="your_secure_secret_key"
```

## Configuring Query Execution with Notebooks and Behaviors

In `surveilr`, query execution is managed through the use of "behaviors," which define how osQuery should run on individual nodes or groups of nodes. A behavior is essentially a collection of queries and associated settings that dictate the configuration of Osquery on the nodes.

These behaviors are associated with "notebooks," which are simply collections of osQuery queries stored in the `code_notebook_cell` table of your RSSD. By default, any row in this table with a `notebook_name` of "osQuery Management Server (Prime)" represents a potential query to be executed. Although these queries won’t execute unless linked to a behavior, the default setup automatically associates them with a behavior, allowing them to be executed without additional configuration.

To add custom queries or modify existing ones, you simply need to insert new entries into the table. Here's an example SQL query to add a new entry:


```sql
INSERT OR REPLACE INTO code_notebook_cell (
        notebook_kernel_id, 
        code_notebook_cell_id, 
        notebook_name, 
        cell_name, 
        interpretable_code, 
        interpretable_code_hash, 
        description, 
        cell_governance
    ) VALUES (
        'SQL',
        <generate a random id>,
        'osQuery Management Server (Prime)',
        'Address Resolution Caches',
        'select * from arp_cache',
        'uyauueu9892982',
        'Address resolution cache, both static and dynamic (from ARP, NDP).',
        '{"osquery-ms-interval":60,"results-uniform-resource-store-jq-filters":["del(.calendarTime, .unixTime, .action, .counter)"],"results-uniform-resource-captured-jq-filters":["{calendarTime, unixTime}"],"targets":["macos","windows","linux"],"singleton":false}'
    );
```

where:
- `cell_name` is the name of the query; it can be any name, and this name is what you'll use to find the results of the query in `uniform_resource`.
- `interpretable_code` is the actual osQuery query to execute.
- `interpretable_code_hash` is the hash of the query.
- `description` is a befitting description of the query.
- `cell_governance` is a JSON field containing configuration settings for the query, most notably the interval, which determines how often the query runs. You can set the interval to any number of seconds.


### Understanding `cell_governance` in Query Notebooks

The `cell_governance` field within a query notebook is a powerful configuration tool that allows you to fine-tune how your queries are executed and how their results are processed. Think of it as a settings panel for each individual query cell. It's defined using JSON, enabling you to specify various parameters.

Here's a breakdown of the available configuration options:

**1. `osquery-ms-interval` (Execution Frequency)**

* **Purpose:** This setting dictates how often a query should be executed, measured in milliseconds.
* **Usage:** By specifying a value here, you control the polling frequency of your query. For example, `{"osquery-ms-interval": 60000}` would execute the query every 60 seconds (60,000 milliseconds).

**2. `results-uniform-resource-store-jq-filters` (Post-Result Processing)**

* **Purpose:** This is an array of [`jq`](https://jqlang.org/) filter expressions. `jq` is a lightweight and flexible command-line JSON processor. These filters are applied to the query results *after* they are received from osQuery, but *before* they are stored in the `uniform_resource` table.
* **Functionality:** These filters allow you to:
    * Remove unwanted fields.
    * Transform data.
    * Filter specific results.
* **Default Filter:** By default, all queries include the following filter: `["del(.calendarTime, .unixTime, .action, .counter)"]`. This removes redundant timestamp and action-related fields.
* **Customization:** You can add or modify filters to suit your needs. For instance, the "All Processes" query might include: `["del(.calendarTime, .unixTime, .action, .counter)", "del(.columns.elapsed_time, .columns.system_time)"]`.

**3. `targets` (Platform Compatibility)**

* **Purpose:** This array specifies the operating systems for which a query is valid.
* **Supported Platforms:** `linux`, `macos`, and `windows`.
* **Usage:** You can include any combination of these platforms in the array. For example:
    * `["linux"]` (query runs only on Linux)
    * `["windows", "macos"]` (query runs on Windows and macOS)
    * `["linux", "macos", "windows"]` (query runs on all platforms)

**4. `singleton` (Unique Result Storage)**

* **Purpose:** This boolean setting determines how query results are stored in the RURS.
* **`true`:** Only one instance of the query result is stored per `node_key`. Subsequent results for the same query on the same node will *update* the existing record, rather than creating a new one. The `updated_at` field will reflect the latest update.
* **`false`:** Each query result is stored as a separate record.
* **Example:** The "Server Uptime" query is typically a singleton because storing every uptime result would create unnecessary duplicates.
* **Importance:** This prevents data redundancy and keeps the RURS clean, especially for queries that produce constantly changing results.

### Notebooks

*   **Default Notebooks:** `surveilr` includes default notebooks with the `notebook_name` "osQuery Management Server (Prime)". These notebooks provide a basic set of queries for common monitoring tasks. You can view these notebooks by running `surveilr admin init` and inspecting the `code_notebook_cell` table.
*   **Custom Notebooks:** You can create your own custom notebooks to define specific sets of queries for different nodes or use cases. When starting the `surveilr` server, you can specify which notebook to use with the `--notebook-name` argument.
*   **Matching Notebooks:** If you don't specify a notebook name, `surveilr` will execute the queries in any notebook with "osQuery Management Server (Prime)" in their `notebook_name`. This allows you to create multiple notebooks and have `surveilr` automatically select the appropriate one based on the node's configuration.

### Behavior Configuration

A behavior in `surveilr` can be configured in two ways:

1.  **Using a Notebook:** You can link a behavior to a notebook by specifying the `notebook_name` of the notebook in the behavior's configuration. This will instruct osQuery to execute all queries in any notebooks that have that name.
2.  **Defining Queries Directly:** You can also define osQuery queries directly within the behavior's configuration. This allows you to create custom sets of queries that are not part of any notebook.

A behavior looks like:
```json
{
  ...,
  "osquery_ms": {
      "code_notebook_name": "osQuery Management Server (Prime)", # if you have a different notebook, you change it here
      "result_filters_notebook_name": "osQuery Management Server Default Filters (Prime)",
      "query": null
  }
}
```

**Note**: The query JSON object should follow this format:
```json
{
  "name1": {
    "query": "write the query here",
    "interval": "number of seconds to execute the query"
  },
  "name2": {
    "query": "write the query here",
    "interval": "number of seconds to execute the query"
  }
}
```

### Default Behavior
If you don't specify a behavior when starting the `surveilr osquery-ms` server, it will by default, execute all queries in any notebook with the `notebook_name` of "osQuery Management Server (Prime)", if you have new queries and want to get them executed with minimal work as possible, just [insert into the `code_notebook_cell`](#creating-and-configuring-query-execution). This provides a basic level of monitoring without requiring explicit configuration

## Starting the `surveilr` Osquery Management Server
With your TLS certificates and enrollment secret in place, you can start the `surveilr` management server using the following command:
```bash
surveilr osquery-ms --cert ./cert.pem --key ./key.pem --enroll-secret "<secret>" --host <ip address of server> -p 8011 --http-port 3070
# If you've set the SURVEILR_OSQUERY_MS_ENROLL_SECRET environment variable, you can omit the --enroll-secret argument
```

### Command Breakdown
- `surveilr osquery-ms`: Initializes the Osquery management server component of `surveilr`.
- `--cert ./cert.pem`: Specifies the path to your TLS certificate.
- `--key ./key.pem`: Specifies the path to your TLS private key.
- `--behavior <behavior_name>`: Specifies the behavior name to use as query configuration for the nodes.
- `--notebook-name <notebook_name>`: Specifies the `cell_name` of the notebook to use in the behavior.
- `--enroll-secret "<secret>"`: Provides the enrollment secret key directly. If you've set the `SURVEILR_OSQUERY_MS_ENROLL_SECRET` environment variable, this argument can be omitted for enhanced security.
  
### Optional Configuration Arguments
`surveilr` offers several optional parameters to customize the server's behavior:
- `--host`: Defines the server's hostname or IP address. Defaults to localhost if not specified.
- `--port`: Sets the HTTPS port for the server to listen on. The default port is 3000.
- `http-port`: Assigns an HTTP port for the server. Traffic directed to this port is automatically redirected to the HTTPS port to ensure secure communication.
- `persist_status_logs`: Denotes whether the server should store osQuery status logs in the RSSD.
- `persist_raw_result_logs`: Specifies whether the server should store the raw result logs in the RSSD in the `ur_ingest_session_osquery_ms_log` table. When this is enabled combined with the option above, there'll be a considrable increase in the RSSD size.

### Full Example With Custom Arguments
```bash
surveilr osquery-ms --cert ./cert.pem --key ./key.pem --enroll-secret "<secret>" --host 0.0.0.0 --port 443 --http-port 80
```

## Configuring Nodes
Each node that you want to manage with osQuery must be configured to communicate with the `surveilr` management server. This involves running the `osqueryd` daemon with specific parameters to establish secure communication and enable enrollment.

To simplify the process, `surveilr` provides two endpoints that serve the `enrollment_secret` and the server certificate.

1. To get the server cerfiticate: 
   ```bash
   sudo curl -s https://osquery-ms.server.com/asset/enroll/cert-prime.pem | sudo tee /etc/ssl/certs/osQuery-cert.pem > /dev/null
   ```
2. Get the enrollment secret by:
   ```bash
   curl https://osquery-ms.server.com/asset/enroll/secret-prime > ./enroll_secret.txt
   ```

### Boundaries

To specify what boundary this node belongs to, set the `SURVEILR_OSQUERY_BOUNDARY` environment variable. You can do this in a few ways:

* **Using `/etc/environment`:** Add the line `SURVEILR_OSQUERY_BOUNDARY=<boundary>` to the `/etc/environment` file. This will make the variable persistent across reboots.
* **Using `export`:** Execute the command `export SURVEILR_OSQUERY_BOUNDARY=<boundary>` in your terminal. This will set the variable for the current session.

Replace `<boundary>` with the desired boundary name.

After setting the variable, confirm it's correctly set by running:

```bash
echo $SURVEILR_OSQUERY_BOUNDARY
```

### Enrollment Process
Run the following command on each node you wish to manage:
```bash
sudo osqueryd --verbose --ephemeral --disable_database \
              --tls_hostname osquery-ms.server.com \
              --tls_server_certs /etc/ssl/certs/osQuery-cert.pem \
              --config_plugin tls \
              --config_tls_endpoint /config \
              --config_refresh=60 \
              --logger_tls_endpoint /logger \
              --logger_plugin tls  \
              --enroll_tls_endpoint /enroll \
              --config_refresh=60 \
              --disable_distributed=false \
              --distributed_tls_read_endpoint=/distributed_read \
              --distributed_tls_write_endpoint=/distributed_write \ 
              --disable_carver=false \
              --carver_compression=true \
              --carver_block_size=2000000 \
              --carver_start_endpoint=/carve_init \
              --carver_continue_endpoint=/carve_block \
              --carver_disable_function=false \
              --enroll_secret_path ./enroll_secret.txt
```

### Detailed Explanation of Arguments
- `sudo osqueryd`: Runs the osQuery daemon with elevated privileges, necessary for system-level monitoring.

- `--tls_hostname osquery-ms.server.com`: Specifies the hostname and port of the `surveilr` management server. Replace `osquery-ms.server.com` with your server's actual address if different.

- `--tls_server_certs /etc/ssl/certs/osQuery-cert.pem`: Points to the TLS certificate used to verify the server's identity, ensuring secure communication.

- `--enroll_secret_path ./enroll_secret.txt`: Points to the file containing the enrollment secret key. This key must match the one configured on the `surveilr` server, either via the environment variable SURVEILR_OSQUERY_MS_ENROLL_SECRET or directly through the --enroll-secret argument.

## Node Enrollment and Configuration
Once the node runs the above `osqueryd` command, it initiates the enrollment process with the `surveilr` management server. Upon successful enrollment, the node begins to receive configuration directives and scheduled queries from the server.

## Visualize Results
To visualize the results of the queries, `surveilr` offers a `web-ui` command which is web interface to visualize the results of the queries for dfferent nodes. To start, you only need to run:
1. `surveilr shell https://surveilr.com/lib/pattern/osquery-ms/package.sql`
2. `surveilr web-ui -p 3050 --host <ip address of server>`

## Load Extra Queries into the RSSD
1. Add your queries into the pattern. Check [here](https://github.com/surveilr/www.surveilr.com/tree/main/lib/pattern/osquery-ms#adding-new-osquery-queries) for more guidance.
2. Run: `surveilr shell https://surveilr.com/lib/pattern/osquery-ms/queries.sql` or `deno run -A https://surveilr.com/lib/pattern/osquery-ms/queries.sql.ts |  surveilr shell`

Head to `http://locahost:3050` and a webpage will appear, click on the `osQuery Server Management` link and you'll be able to see the results of your quries.

# Distributed Queries

## Overview

The distributed query feature allows you to run on-demand queries across all nodes connected to the management server. This is particularly useful for incident response, security investigations, or gathering information that isn't included in your scheduled queries.

## What You Can Do

- Run SQL queries on specific nodes or groups of nodes
- Target queries by platform (Windows, macOS, Linux)
- Use discovery queries to run queries only on nodes that meet certain criteria
- Speed up response times using the accelerate feature
- Track the status of queries and view their results

## Usage Examples

### Creating Queries

#### Query All Nodes

To get a list of running processes from all nodes in your fleet:

```bash
surveilr osquery-ms distributed-query --name "process_list" --query "SELECT * FROM processes LIMIT 10"
```

This will:
- Create a query named "process_list"
- Run it on all registered nodes
- Limit the results to 10 processes per node

#### Query Specific Platforms

To check for running services on Windows machines only:

```bash
surveilr osquery-ms distributed-query --name "windows_services" --query "SELECT * FROM services" --platform "windows"
```

This only sends the query to nodes running Windows.

#### Query with Discovery

To find Chrome extensions, but only on machines that have Chrome installed:

```bash
surveilr osquery-ms distributed-query --name "chrome_extensions" --query "SELECT * FROM chrome_extensions" --discovery "SELECT 1 FROM processes WHERE name LIKE '%chrome%'"
```

The discovery query checks if Chrome is running. If it is, the main query runs to collect extension information.

#### Query a Specific Node

To check network interfaces on a specific node:

```bash
surveilr osquery-ms distributed-query --name "network_interfaces" --query "SELECT * FROM interface_addresses" --node-key "abc123def456"
```

This sends the query only to the node with key "abc123def456".

### Viewing Query Status and Results

#### List All Queries

To see all distributed queries:

```bash
surveilr osquery-ms list-queries
```

This shows all queries including their ID, name, status, and the SQL that was executed.

#### Filter by Status

To see only pending queries that haven't been picked up by nodes yet:

```bash
surveilr osquery-ms list-queries --status "PENDING"
```

Other status values include "SENT" (delivered to node) and "COMPLETE" (results received).

#### View Query Results

To see results for a specific query:

```bash
surveilr osquery-ms list-queries --query-id "1a2b3c4d-5e6f-7g8h-9i0j"
```

Replace the ID with your actual query ID from the list queries command.

### Speeding Up Response Time

#### Accelerate a Node

To make a node check in more frequently for faster query results:

```bash
surveilr osquery-ms accelerate --node-key "abc123def456" --seconds 10
```

This makes the specified node check in every 10 seconds, instead of its normal interval.

#### Remove Acceleration

To return a node to its normal check-in schedule:

```bash
surveilr osquery-ms accelerate --node-key "abc123def456"
```

Omitting the seconds parameter clears the acceleration.


# File Carving 

## Overview

File carving allows you to extract complete files from nodes for further analysis. This guide explains how to use the file carving feature in `surveilr osquery-ms` server. All carved files are automatically extracted and stored in the `uniform_resource` table.

## How File Carving Works

1. `surveilr osquery-ms` server sends a request to an endpoint to carve a specific file or directory.
2. The node breaks the file into chunks and compresses it.
3. The node securely transfers these chunks to the `surveilr osquery-ms` server.
4. The `surveilr osquery-ms` reassembles the file and stores it in a designated directory.
5. The `surveilr osquery-ms` server automatically extracts all files from the carved archive (including nested archives).
6. Extracted files are stored in the `uniform_resource` table with appropriate metadata.
7. Files become immediately available for queries, analysis, and processing


## Quick Start

### 1. Start the server
Before you can use file carving, you need to start the `surveilr osquery-ms` management server:

```bash
surveilr osquery-ms --cert ./cert.pem --key ./key.pem --enroll-secret "<secret>"
```

The server requires specific arguments for file carving to work properly:

| Argument | Description | Default | Required? |
|----------|-------------|---------|-----------|
| `--carve-dir` | Directory to store carved files | `$HOME/surveilr_osqueryms_carves` | No |
| `--carve-max-size` | Maximum allowed size for carved files (bytes) | 104857600 (100MB) | No |
| `--carve-max-blocks` | Maximum number of blocks per carved file | 10000 | No |

For example, to start the server with a custom carve directory and larger size limit:

```bash
surveilr osquery-ms --cert ./cert.pem --key ./key.pem --enroll-secret "<secret>" --carve-dir "/opt/osquery/carves" --carve-max-size 209715200
```

### 2. Request a Carve

To request a file from a specific endpoint:

```bash
surveilr osquery-ms request-carve --node-key "abc123def456" --path "/etc/passwd"
```

This will:
- Send a carve request to the specified node
- Generate a distributed query ID for tracking
- Create a carving session on the server

### 3. Monitor Carve Status

Check the status of ongoing carves:

```bash
surveilr osquery-ms list-carves
```

This shows:
- Carve ID and session ID
- Source node
- Number of blocks received vs. total
- Status (STARTING, IN_PROGRESS, COMPLETED, FAILED)
- File path if completed

### 4. Access Carved Files

Once a carve is completed, the files are automatically:
- Extracted from the archive (handling .tar, .zip, .gz, .zst formats)
- Recursively processed (extracting files from nested archives)
- Stored in the `uniform_resource` table with complete metadata

You can query the extracted files directly from the database:

```sql
SELECT uniform_resource_id, uri, nature, size_bytes, created_at
FROM uniform_resource
WHERE uri LIKE '/etc/%';
```

## Advanced Usage

### Carving Directories

To retrieve an entire directory:

```bash
surveilr osquery-ms request-carve --node-key "abc123def456" --path "/var/log"
```

osquery automatically compresses directories into tar archives before carving. `surveilr osquery-ms` will extract all files from the directory, preserving the original folder structure in the URI paths of the extracted files.

### Filtering Carves by Status

View carves in a specific state:

```bash
surveilr osquery-ms list-carves --status "IN_PROGRESS"
```

Available statuses:
- `STARTING`: Carve request initiated
- `IN_PROGRESS`: Blocks being transferred
- `COMPLETED`: All blocks received, reassembled, and processed
- `FAILED`: Error occurred during carving

### Accelerating Carve Transfers

To speed up carve transfers from a node:

```bash
surveilr osquery-ms accelerate --node-key "abc123def456" --seconds 10
```

This makes the node check in more frequently until the carve completes.

## File Carving Architecture

### File Structure

Carved files are stored in this structure:
```
/path/to/carves/
  ├── node_key_1/
  │   ├── carve_guid_1.tar
  │   └── carve_guid_2.zst
  └── node_key_2/
      └── carve_guid_3.tar
```

The path is always stored as an absolute path for reliable access.