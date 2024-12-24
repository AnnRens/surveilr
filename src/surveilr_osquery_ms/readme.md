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
   - Periodically clean up logs and distributed query results.
