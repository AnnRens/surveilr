# Surveilr Standardized Exit Codes Test Suite

This test suite covers the new standardized exit codes introduced in `surveilr` to allow AI agents and automation scripts to determine error types programmatically. Each specific example scenario provided in the requirements has its own dedicated test case.

## Overview of Exit Codes

| Code | Meaning | Example Scenarios |
|------|---------|-------------------|
| 0 | Success | Command completed without errors |
| 1 | General error | Unclassified error condition |
| 2 | Invalid arguments or command usage | Missing required argument, invalid flag combination |
| 3 | Resource not found | File doesn't exist, database not found, path invalid |
| 4 | Permission denied | Cannot read file, cannot write to directory |
| 5 | Database operation failed | SQL error, connection failed, schema mismatch |
| 6 | Network operation failed | HTTP request failed, connection timeout |
| 64 | Configuration error | Invalid config file, missing required configuration |
| 65 | Data format error | Invalid JSON, malformed CSV, unparseable data |
| 66 | I/O error | Read failure, write failure, disk full |
| 78 | Invalid state or precondition not met | Database not initialized, service not running |

---

## Test Cases

### TC-ExitCode-0-A: Success - Command completed without errors
**Objective:** Verify that a standard command completing successfully returns an exit code of `0`.
**Command:**
```bash
surveilr ingest files -r . --dry-run
```
**Test Steps:**
1. Execute the `surveilr ingest files` command with valid arguments on a valid directory.
2. Check the exit code using `echo $?`.
**Expected Result:** The command completes successfully, displaying the ingest statistics, and the exit code is `0`.
**Actual Result:** [To be updated]

---

### TC-ExitCode-1-A: General error - Unclassified error condition
**Objective:** Verify that an unclassified, unhandled error condition returns an exit code of `1`.
**Command:**
```bash
# Simulating a general unhandled exception using a potentially corrupted or invalid state structure
surveilr --debug ingest files -d /tmp/corrupt_unrecognized.db
```
**Test Steps:**
1. Create a heavily corrupted file that bypasses standard database checks to force an internal panic or unhandled exception.
2. Execute the command and check the exit code.
**Expected Result:** The application exits with a general error and the exit code is `1`.
**Actual Result:** [To be updated]

---

### TC-ExitCode-2-A: Invalid arguments - Missing required argument
**Objective:** Verify that missing a required argument returns an exit code of `2`.
**Command:**
```bash
surveilr profile save
```
**Test Steps:**
1. Execute `profile save` without the required `<NAME>` argument.
2. Check the exit code.
**Expected Result:** The CLI displays an error indicating a missing argument, and the exit code is `2`.
**Actual Result:** [To be updated]

---

### TC-ExitCode-2-B: Invalid command usage - Invalid flag combination
**Objective:** Verify that using an invalid or unsupported flag combination returns an exit code of `2`.
**Command:**
```bash
surveilr admin init --unknown-flag-123
```
**Test Steps:**
1. Execute a command providing an unsupported flag.
2. Check the exit code.
**Expected Result:** The CLI displays an error about an unexpected argument, and the exit code is `2`.
**Actual Result:** [To be updated]

---

### TC-ExitCode-3-A: Resource not found - File doesn't exist
**Objective:** Verify that attempting to read a non-existent file returns an exit code of `3`.
**Command:**
```bash
surveilr capturable-exec test file --fs-path /tmp/definitely_does_not_exist_script.sh
```
**Test Steps:**
1. Run a command specifying a target file that does not exist.
2. Check the exit code.
**Expected Result:** An error indicating the file could not be found is displayed, and the exit code is `3`.
**Actual Result:** [To be updated]

---

### TC-ExitCode-3-B: Resource not found - Database not found
**Objective:** Verify that attempting to access a non-existent database file when expecting an existing one returns an exit code of `3`.
**Command:**
```bash
surveilr ask-ai sql "select 1" -d /tmp/missing_database_file.sqlite.db
```
**Test Steps:**
1. Execute a query operation that requires an existing database, pointing to a missing path.
2. Check the exit code.
**Expected Result:** An error indicating the database cannot be found is displayed, and the exit code is `3`.
**Actual Result:** [To be updated]

---

### TC-ExitCode-3-C: Resource not found - Path invalid
**Objective:** Verify that providing an invalid root path for ingestion returns an exit code of `3`.
**Command:**
```bash
surveilr ingest files -r /invalid/path/directory_not_here
```
**Test Steps:**
1. Run `ingest files` specifying a directory path that is entirely invalid.
2. Check the exit code.
**Expected Result:** An error stating the path is invalid or missing is shown, and the exit code is `3`.
**Actual Result:** [To be updated]

---

### TC-ExitCode-4-A: Permission denied - Cannot read file
**Objective:** Verify that trying to ingest a file without read permissions returns an exit code of `4`.
**Command:**
```bash
surveilr ingest files -r /root/secure_files/
```
**Test Steps:**
1. As a non-root user, attempt to ingest a directory or file that restricts read access (e.g., owned by root with 700 permissions).
2. Check the exit code.
**Expected Result:** A permission denied error is shown for reading, and the exit code is `4`.
**Actual Result:** [To be updated]

---

### TC-ExitCode-4-B: Permission denied - Cannot write to directory
**Objective:** Verify that attempting to initialize or write to a database in a directory lacking write permissions returns an exit code of `4`.
**Command:**
```bash
surveilr admin init -d /usr/bin/restricted_write.db
```
**Test Steps:**
1. Execute `admin init` specifying a database path in a system directory where the user lacks write access.
2. Check the exit code.
**Expected Result:** A permission denied error is shown for writing, and the exit code is `4`.
**Actual Result:** [To be updated]

---

### TC-ExitCode-5-A: Database operation failed - SQL error
**Objective:** Verify that an invalid SQL query execution returns an exit code of `5`.
**Command:**
```bash
surveilr shell --cmd "SELECT * FROM non_existent_table_123;" -d resource-surveillance.sqlite.db
```
**Test Steps:**
1. Ensure the target database is initialized.
2. Execute a command containing syntactically invalid SQL or a query for a non-existent table.
3. Check the exit code.
**Expected Result:** An SQL error (e.g., "no such table") is output, and the exit code is `5`.
**Actual Result:** 
```
Error: no such table: non_existent_table_123: Error code 1: SQL logic error
Exit Code: 5
```

---

### TC-ExitCode-5-B: Database operation failed - Connection failed
**Objective:** Verify that failing to establish a connection to an external or specific database returns an exit code of `5`.
**Command:**
```bash
# Simulating a database lock or connection constraint failure
surveilr shell --cmd "select 1" -d locked_database.db
```
**Test Steps:**
1. Obtain an exclusive lock on an SQLite database using another process.
2. Attempt to query the locked database using `surveilr`.
3. Check the exit code.
**Expected Result:** A database connection or locking failure error is shown, and the exit code is `5`.
**Actual Result:** 
```
Error: [DbConn::new] SQLite database locked_database.db: automatic extension loading failed: : Error code 5: database is locked
Exit Code: 5
```

---

### TC-ExitCode-5-C: Database operation failed - Schema mismatch
**Objective:** Verify that operations expecting a specific schema fail gracefully with an exit code of `5` if the schema mismatches.
**Command:**
```bash
surveilr admin merge -c corrupted_schema_candidate.db -d merged.db
```
**Test Steps:**
1. Create a sqlite database with valid sqlite format but missing required surveilr schemas.
2. Attempt to merge it into another database.
3. Check the exit code.
**Expected Result:** An error regarding schema mismatch or missing expected tables is thrown, and the exit code is `5`.
**Actual Result:** [To be updated]

---

### TC-ExitCode-6-A: Network operation failed - HTTP request failed
**Objective:** Verify that failing to reach an HTTP endpoint returns an exit code of `6`.
**Command:**
```bash
surveilr ask-ai sql "select 1" --llm-endpoint http://invalid.domain.local/api
```
**Test Steps:**
1. Execute an AI operation specifying a non-existent or down HTTP endpoint.
2. Check the exit code.
**Expected Result:** An HTTP request failure error (e.g., connection refused or DNS resolution failed) is output, and the exit code is `6`.
**Actual Result:** [To be updated]

---

### TC-ExitCode-6-B: Network operation failed - Connection timeout
**Objective:** Verify that a network connection timing out returns an exit code of `6`.
**Command:**
```bash
surveilr ingest imap -a 10.255.255.1 --port 993 -u test -p test
```
**Test Steps:**
1. Execute the IMAP ingest command against a non-routable IP address that drops packets, forcing a timeout.
2. Check the exit code.
**Expected Result:** A network or connection timeout error is thrown, and the exit code is `6`.
**Actual Result:** [To be updated]

---

### TC-ExitCode-64-A: Configuration error - Invalid config file
**Objective:** Verify that attempting to load a malformed configuration profile returns an exit code of `64`.
**Command:**
```bash
surveilr profile show malformed_profile
```
**Test Steps:**
1. Corrupt the contents of a saved profile so that it contains invalid syntax or data.
2. Attempt to show or use the profile.
3. Check the exit code.
**Expected Result:** A configuration parsing error is displayed, and the exit code is `64`.
**Actual Result:** [To be updated]

---

### TC-ExitCode-64-B: Configuration error - Missing required configuration
**Objective:** Verify that a missing piece of required configuration data returns an exit code of `64`.
**Command:**
```bash
surveilr ingest imap microsoft-365 --mode client-credential --client-id "123" --client-secret "456"
# Missing --tenant-id
```
**Test Steps:**
1. Run a command that requires a complex set of configurations (like MS365 ClientCredential) but omit one of the conditionally required pieces.
2. Check the exit code.
**Expected Result:** A configuration missing error is shown, and the exit code is `64`.
**Actual Result:** [To be updated]

---

### TC-ExitCode-65-A: Data format error - Invalid JSON
**Objective:** Verify that providing invalid JSON to a command that parses it returns an exit code of `65`.
**Command:**
```bash
echo '{"invalid": "json"' | surveilr ingest tasks --stdin
```
**Test Steps:**
1. Pipe malformed JSON data to `ingest tasks`.
2. Check the exit code.
**Expected Result:** A JSON parsing error is output, and the exit code is `65`.
**Actual Result:** [To be updated]

---

### TC-ExitCode-65-B: Data format error - Malformed CSV
**Objective:** Verify that transforming a malformed CSV returns an exit code of `65`.
**Command:**
```bash
surveilr orchestrate transform-csv --file broken_data.csv
```
**Test Steps:**
1. Provide a CSV file with broken formatting (e.g., inconsistent columns or unescaped quotes).
2. Attempt to transform it using `orchestrate transform-csv`.
3. Check the exit code.
**Expected Result:** A CSV format error is reported, and the exit code is `65`.
**Actual Result:** [To be updated]

---

### TC-ExitCode-65-C: Data format error - Unparseable data
**Objective:** Verify that attempting to process unparseable/binary data as text returns an exit code of `65`.
**Command:**
```bash
cat /dev/urandom | head -c 100 | surveilr capturable-exec test task -s
```
**Test Steps:**
1. Pipe raw binary or completely unparseable data into a text-task ingestion stream.
2. Check the exit code.
**Expected Result:** A parsing failure regarding data format is shown, and the exit code is `65`.
**Actual Result:** [To be updated]

---

### TC-ExitCode-66-A: I/O error - Read failure
**Objective:** Verify that an I/O error when reading from a device or file returns an exit code of `66`.
**Command:**
```bash
# Simulating a read failure from a block device or broken pipe
surveilr ingest files -r /dev/faulty_device
```
**Test Steps:**
1. Trigger a read operation on a file descriptor that forces an I/O error (e.g., a broken named pipe or simulated failing block device).
2. Check the exit code.
**Expected Result:** An I/O read failure error is generated, and the exit code is `66`.
**Actual Result:** [To be updated]

---

### TC-ExitCode-66-B: I/O error - Write failure
**Objective:** Verify that an I/O error when writing (e.g., to a read-only filesystem) returns an exit code of `66`.
**Command:**
```bash
surveilr admin init -d /sys/fs/cgroup/test.db
```
**Test Steps:**
1. Run a command that attempts to write a database to a location where standard file I/O operations inherently fail or are read-only mounts.
2. Check the exit code.
**Expected Result:** An I/O write failure is reported, and the exit code is `66`.
**Actual Result:** [To be updated]

---

### TC-ExitCode-66-C: I/O error - Disk full
**Objective:** Verify that attempting to write when the disk is full returns an exit code of `66`.
**Command:**
```bash
# Simulating writing to a full partition
surveilr ingest files -r /large_dataset -d /mnt/full_disk/database.db
```
**Test Steps:**
1. Mount a small filesystem (e.g., `tmpfs` of 1MB) and fill it completely.
2. Attempt to ingest data or write the `surveilr` database to that full partition.
3. Check the exit code.
**Expected Result:** An I/O error specifically indicating "No space left on device" is shown, and the exit code is `66`.
**Actual Result:** [To be updated]

---

### TC-ExitCode-78-A: Invalid state or precondition - Database not initialized
**Objective:** Verify that running a command requiring an initialized database fails with an exit code of `78` when the database is empty or uninitialized.
**Command:**
```bash
surveilr mcp server -d empty_file.db
```
**Test Steps:**
1. Create a completely empty file `empty_file.db`.
2. Run `mcp server` pointing to this uninitialized database.
3. Check the exit code.
**Expected Result:** An error stating that the database is not properly initialized or lacks required tables is shown, and the exit code is `78`.
**Actual Result:** [To be updated]

---

### TC-ExitCode-78-B: Invalid state or precondition - Service not running
**Objective:** Verify that expecting a service to be running when it is not (or port conflicts) returns an exit code of `78`.
**Command:**
```bash
# Simulating starting a service when preconditions aren't met, e.g. port in use
surveilr mcp server
```
**Test Steps:**
1. Bind the default `surveilr mcp server` port with another application using `nc` or similar.
2. Attempt to start the `surveilr mcp server`.
3. Check the exit code.
**Expected Result:** An error regarding invalid state (port already in use / service precondition failed) is displayed, and the exit code is `78`.
**Actual Result:** [To be updated]
