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

## Creating Behaviors

`surveilr` uses the concept of "behaviors" to manage osQuery configurations on your nodes. A behavior is essentially a set of queries and settings that define how osQuery operates on a particular node or group of nodes.

Behaviors in `surveilr` are linked to "notebooks." A notebook is simply a collection of osQuery queries stored in the `code_notebook_cell` table in your RSSD. Each "cell" in the notebook contains a named query and an interval at which that query should be executed.

### Notebooks

*   **Default Notebook:** `surveilr` includes a default notebook with the `cell_name` "surveilr osquery-ms config queries." This notebook provides a basic set of queries for common monitoring tasks. You can view this notebook by running `surveilr admin init` and inspecting the `code_notebook_cell` table.
*   **Custom Notebooks:** You can create your own custom notebooks to define specific sets of queries for different nodes or use cases. When starting the `surveilr` server, you can specify which notebook to use with the `--notebook-name` argument.
*   **Matching Notebooks:** If you don't specify a notebook name, `surveilr` will use a regular expression to match all notebooks with "osquery-ms" in their `cell_name`. This allows you to create multiple notebooks and have `surveilr` automatically select the appropriate one based on the node's configuration.

### Behavior Configuration

A behavior in `surveilr` can be configured in two ways:

1.  **Using a Notebook:** You can link a behavior to a notebook by specifying the `cell_name` of the notebook in the behavior's configuration. This will instruct osQuery to execute all the queries defined in that notebook.
2.  **Defining Queries Directly:** You can also define osQuery queries directly within the behavior's configuration. This allows you to create custom sets of queries that are not part of any notebook.

### Creating Behaviors with the `surveilr_osquery_ms_create_behaviour` Function

`surveilr` provides a convenient SQLite function to create behaviors:

```sql
surveilr_osquery_ms_create_behaviour(<behavior_name>, <cell_name>, <query_json>)
```
- <behavior_name>: The name of the behavior you want to create.
- <cell_name> (optional): The cell_name of the notebook you want to link to this behavior.
- <query_json> (optional): A JSON object defining custom queries for this behavior.

### Example Usage:

To create a behavior named "initial-behavior" that uses the default notebook:
```bash
surveilr shell --cmd "select surveilr_osquery_ms_create_behaviour('initial-behaviour', 'new osquery-ms query');"
```

To create a behavior named "custom-behavior" with custom queries:
```bash
surveilr shell --cmd "select surveilr_osquery_ms_create_behaviour('custom-behavior', NULL, '{\"tls_proc\": {\"query\": \"select * from processes\", \"interval\": 60}, \"routes\": {\"query\": \"SELECT * FROM routes WHERE destination = ''''::1''''\", \"interval\": 60}}');"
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
If you don't specify a behavior when starting the `surveilr osquery-ms` server, it will use a default configuration that matches all notebooks with "osquery-ms" in their `cell_name`. This provides a basic level of monitoring without requiring explicit configuration

<!-- `surveilr` utilizes the concept of behaviors and notebooks to manage node configurations. A `code_notebook` is a row in the `code_notebook_cell` table which defines some default assets for series of use cases in `surveilr`. A `surveilr osquery-ms` behavior contains both a `cell_name` (the name of the cell in the `code_notebook_cell` table) and a query JSON object. Both of these can be combined or only one can be utilized. A default notebook with the `cell_name` `surveilr osquery-ms config queries` has been created. To view this in your RSSD, run `surveilr admin init` incase you can't find it the `code_notebook_cell` table. Multiple notebooks can be created and `surveilr` will match all `cell_name`s with `osquery-ms` in it, that is, a regular expression. this can be configured or changed by passing `--notebook-name <custom name>` while starting the server, but if nothing is passed, all you just need to do is create new rows with your queries and make sure "osqery-ms" is included somewhere in the `cell_name`

**Note**: If no behvaior is passed, `surveilr` uses a default configuration as follows. This means match all notebooks that contains `osquery-ms` in the `cell_name`.
```json
{
  "surveilr-cli": {
    ...
    "osquery_ms": {
      "cell_name": "osquery-ms",
      "query": null
    }
  }
}
```

To create a new behavior, an SQLite function to make that easy is available by just running, for example:
```bash
surveilr shell --cmd "select surveilr_osquery_ms_create_behaviour('initial-behaviour', 'new osquery-ms config');
```
or to also add extra queries
```bash
surveilr shell --cmd "select surveilr_osquery_ms_create_behaviour('initial-behaviour', 'new osquery-ms config' '{\"tls_proc\": {\"query\": \"select * from processes\", \"interval\": 60}, \"routes\": {\"query\": \"SELECT * FROM routes WHERE destination = ''::1''\", \"interval\": 60}}');"
```
The first argument is the name of the behavior, the second is an optional string which is the `cell_name` of a notebook and the third is an optional JSON configuration of the queries. Each query is an object with a name in the format:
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
``` -->
## Starting the `surveilr` Osquery Management Server
With your TLS certificates and enrollment secret in place, you can start the `surveilr` management server using the following command:
```bash
surveilr osquery-ms --cert ./cert.pem --key ./key.pem --enroll-secret "<secret>" --behavior "initial-behaviour" 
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

### Full Example With Custom Arguments
```bash
surveilr osquery-ms --cert ./cert.pem --key ./key.pem --enroll-secret "<secret>" --host 0.0.0.0 --port 443 --http-port 80
```

## Configuring Osquery Nodes
Each node that you want to manage with Osquery must be configured to communicate with the `surveilr` management server. This involves running the `osqueryd` daemon with specific parameters to establish secure communication and enable enrollment.

### Enrollment Process
Run the following command on each node you wish to manage:
```bash
sudo osqueryd --verbose --ephemeral --disable_database \
             --tls_hostname localhost:3000 \
             --tls_server_certs ./cert.pem \
             --config_plugin tls \
             --config_tls_endpoint /config \
             --logger_tls_endpoint /logger \
             --logger_plugin tls  \
             --enroll_tls_endpoint /enroll \
             --enroll_secret_path ./enroll_secret.txt
```

### Detailed Explanation of Arguments
- `sudo osqueryd`: Runs the Osquery daemon with elevated privileges, necessary for system-level monitoring.

- `--verbose`: Enables verbose logging for easier troubleshooting and monitoring of Osquery's activity.

- `--ephemeral`: Runs Osquery without persistent storage. This is useful for environments where data persistence is managed externally.

- `--disable_database`: Disables the local SQLite database, ensuring that all data is sent directly to the management server.

- `--tls_hostname localhost:3000`: Specifies the hostname and port of the `surveilr` management server. Replace `localhost:3000` with your server's actual address if different.

- `--tls_server_certs ./cert.pem`: Points to the TLS certificate used to verify the server's identity, ensuring secure communication.

- `--config_plugin tls`: Indicates that the configuration plugin uses TLS to fetch configurations from the server.

- `--config_tls_endpoint /config`: Defines the HTTP endpoint on the server from which the node fetches its configuration.

- `--logger_tls_endpoint /logger`: Sets the endpoint where Osquery sends its logs. This ensures that all logging data is securely transmitted to the management server.

- `--logger_plugin tls`: Specifies that logging data is sent over TLS for security.

- `--enroll_tls_endpoint /enroll`: Designates the enrollment endpoint on the server. This is where the node sends its enrollment request.

- `--enroll_secret_path ./enroll_secret.txt`: Points to the file containing the enrollment secret key. This key must match the one configured on the `surveilr` server, either via the environment variable SURVEILR_OSQUERY_MS_ENROLL_SECRET or directly through the --enroll-secret argument.

_Ensure that the enroll_secret.txt file contains the exact secret key used by the `surveilr osquery-ms` server to prevent enrollment failures._


## Node Enrollment and Configuration
Once the node runs the above `osqueryd` command, it initiates the enrollment process with the `surveilr` management server. Upon successful enrollment, the node begins to receive configuration directives and scheduled queries from the server.

### Understanding Behaviors and Configurations
`surveilr` utilizes the concept of behaviors to manage node configurations. A behavior defines the set of queries, configurations, and logging parameters that a node adheres to. Here's how to manage behaviors:

1. **Retrieve Node Key**: Each node is assigned a unique `node_key` upon enrollment. This key is essential for identifying and managing the node within `surveilr`.

2. **Retrieve Behavior ID**: Use the `node_key` to fetch the corresponding behavior_id associated with the node. This can be done using the following SQLite function: `behavior_id = surveilr_osquery_ms_retrieve_behavior_id(<node_key>)`
  
3. **Modify Behavior**: Access the behavior table and update the `osquery_ms` section within the desired behavior. This allows you to tailor the Osquery configuration, including scheduled queries and logging settings.

4. **Create a New Behavior**: If an entirely new configuration is needed, use the `surveilr_osquery_ms_create_behaviour(<behavior_name>, <json>)`
  
<!-- ## Usage 
Setting up an Osquery managemnt server with `surveilr` is quite easy. All you need is a key and certificate for TLS authentication and secret key for enrollment. The secrte key can be set with this environment variable `SURVEILR_OSQUERY_MS_ENROLL_SECRET`. With those in hand, uou can just run:

```bash
surveilr osquery-ms --cert ./cert.pem --key ./key.pem --enroll-secret "" # if you've set the env, you can omoit this arg
```
This starts the management server and there are optional arguments to configure the server:
- `--host`: sets the host of the server, without being passed, it defaults to localhost
- `--port`: The HTTPS port to bind the server to, defaults to 3000
- `http-port`: The HTTP port to bind the server to. Note, traffic directed to the HTTP port is redirected to the HTTPS port.

Now, for each node, run the following command
```bash
sudo osqueryd --verbose --ephemeral --disable_database \
                      --tls_hostname localhost:3000 \
                      --tls_server_certs ./cert.pem \
                      --config_plugin tls \
                      --config_tls_endpoint /config \
                      --logger_tls_endpoint /logger \
                      --logger_plugin tls  \
                      --enroll_tls_endpoint /enroll \
                      --enroll_secret_path ./enroll_secret.txt
```
The `--enroll_secret_path` argument is a file that contains the same secret key you passed to `surveilr`, either by setting the env or passing it through the command line.

## Configuration
After these and verification is complete, the node will receive configuration requests from the server (that is the osquery-ms server by `surveilr`) and it will execute them at intervals. A default configuration will be created for every node by linking it to a `behaviour`. The behavior table describes how a node is configured. To add or edit a new behavior, get the `node_key` of the node in question, using that, you can retrieve the `behavior_id` using this function `surveilr_osquery_ms_retrieve_behavior_id(<node_key>)`, then go to the `behavior_table` and edit the `osquery_ms` section in the behaviour. To set and entirely new configuration for a node, create a new behavior, get the id and pass it to the function, `surveilr_osquery_ms_update_behavior(<behavior_id>)`, this will take effect the next time the node makes a request to the osquery-ms server.

# Implementation

## Endpoints

### /enroll
- **Method**: POST
- **Purpose**: Authenticate nodes and assign them a `node_key`.
- **Request Body**:
  ```json
  {
      "enroll_secret": "secret123",
      "host_identifier": "node123",
      "host_details": {
          "os_version": {
              "platform": "linux",
              "version": "5.15.0"
          },
          "osquery_info": {
              "version": "5.8.0"
          },
          "system_info": {
              "hostname": "example-host",
              "uuid": "123e4567-e89b-12d3-a456-426614174000"
          }
      }
  }
  ```
- **Response**:
  - On success:
    ```json
    {
        "node_key": "unique_node_key"
    }
    ```
  - On failure:
    ```json
    {
        "node_invalid": true
    }
    ```

### /config
- **Method**: POST
- **Purpose**: Provide the configuration for a node based on its `node_key`.
- **Request Body**:
  ```json
  {
      "node_key": "unique_node_key"
  }
  ```
- **Response**:
  ```json
  {
      "schedule": {
          "tls_proc": {
              "query": "SELECT * FROM processes;",
              "interval": 10
          },
          "system_info": {
              "query": "SELECT * FROM osquery_info;",
              "interval": 30
          }
      },
      "node_invalid": false
  }
  ```

### /log
- **Method**: POST
- **Purpose**: Accept logs submitted by nodes.
- **Request Body**:
  ```json
  {
      "node_key": "unique_node_key",
      "log_type": "result",
      "data": [
          {
              "query_name": "tls_proc",
              "columns": {
                  "pid": 1234,
                  "name": "example-process"
              }
          }
      ]
  }
  ```
- **Response**:
  {}

### /distributed_read
- **Method**: POST
- **Purpose**: Provide ad-hoc distributed queries to nodes.
- **Request Body**:
  ```json
  {
      "node_key": "unique_node_key"
  }
  ```
- **Response**:
  ```json
  {
      "queries": {
          "query_id_1": "SELECT * FROM osquery_info;",
          "query_id_2": "SELECT * FROM processes;"
      },
      "node_invalid": false
  }
  ```

### /distributed_write
- **Method**: POST
- **Purpose**: Accept results of distributed queries from nodes.
- **Request Body**:
  ```json
  {
      "node_key": "unique_node_key",
      "queries": {
          "query_id_1": [
              {
                  "column1": "value1",
                  "column2": "value2"
              }
          ],
          "query_id_2": []
      },
      "statuses": {
          "query_id_1": 0,
          "query_id_2": 1
      }
  }
  ```
- **Response**:
  ```json
  {}
  ```

## Database Operations

### 1. Node Enrollment
- Insert a new record into the `nodes` table.
- Example SQL:
  ```sql
  INSERT INTO nodes (node_key, host_identifier, tls_cert_subject, os_version, platform)
  VALUES (?, ?, ?, ?, ?);
  ```

### 2. Configuration Lookup
- Query the `configurations` table for the node’s specific configuration.
- Example SQL:
  ```sql
  SELECT config_json FROM configurations
  WHERE node_id = (SELECT id FROM nodes WHERE node_key = ?);
  ```

### 3. Log Storage
- Insert logs into the `logs` table.
- Example SQL:
  ```sql
  INSERT INTO logs (node_id, log_type, log_data)
  VALUES ((SELECT id FROM nodes WHERE node_key = ?), ?, ?);
  ```

### 4. Distributed Query Management
- **Insert a new distributed query**:
  ```sql 
  INSERT INTO distributed_queries (query_id, query_text, discovery_query)
  VALUES (?, ?, ?);
  ```
- **Store query results**:
  ```sql
  INSERT INTO distributed_query_results (query_id, node_id, result_data)
  VALUES (?, (SELECT id FROM nodes WHERE node_key = ?), ?);
  ```

## Workflow

1. **Enrollment**:
   - Node calls `/enroll` with an `enroll_secret` and `host_identifier`.
   - Server validates the secret and assigns a `node_key`.

2. **Configuration Retrieval**:
   - Node calls `/config` with its `node_key`.
   - Server retrieves the configuration from the database and responds.

3. **Log Submission**:
   - Node calls `/log` to submit logs.
   - Server validates the `node_key` and stores the logs.

4. **Distributed Queries**:
   - Admin creates a distributed query, which is stored in the database.
   - Nodes call `/distributed_read` to fetch queries.
   - Nodes execute queries and call `/distributed_write` to return results.

5. **Monitoring and Cleanup**:
   - Use the `last_seen` column in the `nodes` table to track active nodes.
   - Periodically clean up logs and distributed query results. -->
