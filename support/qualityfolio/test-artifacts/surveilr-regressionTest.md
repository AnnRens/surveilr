---
doc-classify:
  - select: heading[depth="1"]
    role: project
  - select: heading[depth="2"]
    role: plan
  - select: heading[depth="3"]
    role: suite
  - select: heading[depth="4"]
    role: case
  - select: heading[depth="5"]
    role: evidence
---

# Surveilr Regression

@id SURVEILR-REGRESSION

This project validates **core CLI functionality**, **data ingestion**, **orchestration**, **schema integrity**, and **developer experience (DX) equivalence** across all major commands of `surveilr`.

**Objectives**

- Validate CLI help outputs for all major subcommands.
- Validate database initialization, ingestion, and orchestration workflows.
- Verify schema integrity across all core tables and views.
- Validate shell, merge, and DX equivalence behaviors.
- Maintain audit-ready evidence for regression cycle **1.0**.

**Risks**

- CLI command output format changes across versions.
- Schema migrations breaking existing table structures.
- Orchestration pipeline failures on edge-case inputs.

---

## Surveilr Comprehensive Regression Plan

@id PLAN-REQ-SUR-001

```yaml HFM
plan-name: surveilr-comprehensive-regression-plan
plan-date: 03-15-2026
created-by: QA Team
```

**Objectives**

- Execute all **28 regression test cases**.
- Validate CLI help, admin, ingest, orchestrate, shell, merge, and IMAP.
- Capture automated evidence for all test cases.

**Cycle Goals**

- Execute all **28 test cases** in regression cycle **1.0**.
- All tests expected to pass with `ok` status.

**Acceptance Criteria**

- The **Solutions footer** contains all expected role-based links.
- Clicking any role-based link in the footer navigates to the correct role landing page.
- The breadcrumb displays the correct path (`Home / Role / [Role Name]`) and the **Home** segment is clickable.
- All **CTA links** on each role-based page function as expected, leading to the correct target pages.
- No broken links, 4xx/5xx errors, or unexpected redirects occur.
- The UI/UX is consistent across all role-based landing pages.

---

### Surveilr Comprehensive Regression Suite

@id SUITE-REQ-SUR-001

```yaml HFM
suite-name: surveilr-comprehensive-regression-suite
suite-date: 03-15-2026
created-by: QA Team
```

**Scope**

- CLI functions: version, mask, eval, text, regexp, lines, vsv.
- Web UI server availability.
- Admin operations: credentials, init, merge.
- Doctor: system diagnostics.
- File ingestion: dry-run, stats, multi-tenant, CSV auto-transform.
- Orchestration: HTML, XML transforms.
- Shell: SQL execution, engine comparison.
- IMAP: account ingestion, attachments, filtering.

**Test Cases**

- **SURVEILR-REGRESSION-001** – surveilr specific functions
- **SURVEILR-REGRESSION-002** – eval function: execute arbitrary SQL and returns the result as string
- **SURVEILR-REGRESSION-003** – eval function: joins multiple result values
- **SURVEILR-REGRESSION-004** – eval function: Joins multiple result rows into a single string
- **SURVEILR-REGRESSION-005** – text functions
- **SURVEILR-REGRESSION-006** – regexp functions
- **SURVEILR-REGRESSION-007** – sqlite_lines
- **SURVEILR-REGRESSION-008** – vsv functions
- **SURVEILR-REGRESSION-009** – web-ui server availability
- **SURVEILR-REGRESSION-010** – web-ui server using just surveilr
- **SURVEILR-REGRESSION-011** – set env variables with credentials command
- **SURVEILR-REGRESSION-012** – initialize empty rssd
- **SURVEILR-REGRESSION-013** – merge RSSDs
- **SURVEILR-REGRESSION-014** – surveilr doctor
- **SURVEILR-REGRESSION-015** – file ingestion - dry run and stats
- **SURVEILR-REGRESSION-016** – capturable executables
- **SURVEILR-REGRESSION-017** – task ingestion # SKIP
- **SURVEILR-REGRESSION-018** – file ingestion
- **SURVEILR-REGRESSION-019** – multitenancy file ingestion
- **SURVEILR-REGRESSION-020** – csv auto transformation
- **SURVEILR-REGRESSION-021** – orchestration and transformations
- **SURVEILR-REGRESSION-022** – shell command - comprehensive tests
- **SURVEILR-REGRESSION-023** – shell command - SQL comment parsing tests
- **SURVEILR-REGRESSION-024** – IMAP Ingestion - Comprehensive Tests
- **SURVEILR-REGRESSION-025** – IMAP Attachment Extraction Tests
- **SURVEILR-REGRESSION-026** – IMAP Error Handling Tests
- **SURVEILR-REGRESSION-027** – IMAP Gmail-Specific Tests
- **SURVEILR-REGRESSION-028** – Cleanup - Remove test databases

---

#### surveilr specific functions

@id SURVEILR-REGRESSION-001

```yaml HFM
requirementID: REQ-SUR-001
Priority: High
Tags: ["CLI Functions"]
Scenario Type: Happy Path
Execution Type: Automation
```

**Description**

Verify surveilr specific functions like `surveilr_version()` and `surveilr_mask()`.

**Preconditions**

- [x] surveilr binary is installed and accessible via the command line.
- [x] Test working directory is clean and writable.
- [x] All required test fixtures and SQL files are in place.

**Steps**

- [x] Execute `surveilr --version` to get binary version.
- [x] Execute `surveilr shell --cmd "SELECT surveilr_version();"`.
- [x] Execute `surveilr shell --cmd "SELECT surveilr_mask('1234567890');"`.

**Expected Results**

- [x] `surveilr_version()` matches the CLI version.
- [x] `surveilr_mask()` correctly masks the input string.

##### Evidence

@id SURVEILR-REGRESSION-001

```yaml HFM
cycle: 3.50.0
cycle-date: 05-09-2026
severity: Low
assignee: Ann Jose
status: passed
```

---

#### eval function: execute arbitrary SQL and returns the result as string

@id SURVEILR-REGRESSION-002

```yaml HFM
requirementID: REQ-SUR-001
Priority: High
Tags: ["CLI Functions"]
Scenario Type: Happy Path
Execution Type: Automation
```

**Description**

Verify that `eval()` function can execute arbitrary SQL and return results as string.

**Preconditions**

- [x] surveilr binary is installed and accessible via the command line.
- [x] Test working directory is clean and writable.
- [x] All required test fixtures and SQL files are in place.

**Steps**

- [x] Execute `surveilr shell --cmd "select eval('select 42')"`.
- [x] Execute `surveilr shell --cmd "select eval('select 10 + 32')"`.

**Expected Results**

- [x] `eval()` returns the expected result (42).

##### Evidence

@id SURVEILR-REGRESSION-002

```yaml HFM
cycle: 3.50.0
cycle-date: 05-09-2026
severity: Low
assignee: Ann Jose
status: passed
```

---

#### eval function: joins multiple result values

@id SURVEILR-REGRESSION-003

```yaml HFM
requirementID: REQ-SUR-001
Priority: High
Tags: ["CLI Functions"]
Scenario Type: Happy Path
Execution Type: Automation
```

**Description**

Verify that `eval()` joins multiple result values with separators.

**Preconditions**

- [x] surveilr binary is installed and accessible via the command line.
- [x] Test working directory is clean and writable.
- [x] All required test fixtures and SQL files are in place.

**Steps**

- [x] Execute `surveilr shell --cmd "select eval('select 1, 2, 3')"`.
- [x] Execute `surveilr shell --cmd "select eval('select 1, 2, 3', '|')"`.

**Expected Results**

- [x] Results are joined by space or custom separator.

##### Evidence

@id SURVEILR-REGRESSION-003

```yaml HFM
cycle: 3.50.0
cycle-date: 05-09-2026
severity: Low
assignee: Ann Jose
status: passed
```

---

#### eval function: Joins multiple result rows into a single string

@id SURVEILR-REGRESSION-004

```yaml HFM
requirementID: REQ-SUR-001
Priority: High
Tags: ["CLI Functions"]
Scenario Type: Happy Path
Execution Type: Automation
```

**Description**

Verify that `eval()` joins multiple rows into a single string.

**Preconditions**

- [x] surveilr binary is installed and accessible via the command line.
- [x] Test working directory is clean and writable.
- [x] All required test fixtures and SQL files are in place.

**Steps**

- [x] Execute `surveilr shell --cmd "select eval('select 1; select 2; select 3;')"` .

**Expected Results**

- [x] Rows are joined into "1 2 3".

##### Evidence

@id SURVEILR-REGRESSION-004

```yaml HFM
cycle: 3.50.0
cycle-date: 05-09-2026
severity: Low
assignee: Ann Jose
status: passed
```

---

#### text functions

@id SURVEILR-REGRESSION-005

```yaml HFM
requirementID: REQ-SUR-001
Priority: High
Tags: ["CLI Functions"]
Scenario Type: Happy Path
Execution Type: Automation
```

**Description**

Verify various text functions: substring, slice, right, index.

**Preconditions**

- [x] surveilr binary is installed and accessible via the command line.
- [x] Test working directory is clean and writable.
- [x] All required test fixtures and SQL files are in place.

**Steps**

- [x] Execute `surveilr shell --cmd "select text_substring('hello world', 7);"`.
- [x] Execute `surveilr shell --cmd "select text_slice('hello world', 7);"`.
- [x] Execute `surveilr shell --cmd "select text_right('hello world', 5);"`.
- [x] Execute `surveilr shell --cmd "select text_index('hello yellow', 'ello');"`.

**Expected Results**

- [x] Correct string manipulations are performed.

##### Evidence

@id SURVEILR-REGRESSION-005

```yaml HFM
cycle: 3.50.0
cycle-date: 05-09-2026
severity: Low
assignee: Ann Jose
status: passed
```

---

#### regexp functions

@id SURVEILR-REGRESSION-006

```yaml HFM
requirementID: REQ-SUR-001
Priority: High
Tags: ["CLI Functions"]
Scenario Type: Happy Path
Execution Type: Automation
```

**Description**

Verify regular expression functions: like, substr, capture, replace.

**Preconditions**

- [x] surveilr binary is installed and accessible via the command line.
- [x] Test working directory is clean and writable.
- [x] All required test fixtures and SQL files are in place.

**Steps**

- [x] Execute `surveilr shell --cmd "select regexp_like('the year is 2021', '[0-9]+');"`.
- [x] Execute `surveilr shell --cmd "select regexp_substr('the year is 2021', '[0-9]+');"`.
- [x] Execute `surveilr shell --cmd "select regexp_replace('the year is 2021', '[0-9]+', '2050');"`.

**Expected Results**

- [x] Regex operations return expected boolean/string values.

##### Evidence

@id SURVEILR-REGRESSION-006

```yaml HFM
cycle: 3.50.0
cycle-date: 05-09-2026
severity: Low
assignee: Ann Jose
status: passed
```

---

#### sqlite_lines

@id SURVEILR-REGRESSION-007

```yaml HFM
requirementID: REQ-SUR-001
Priority: Medium
Tags: ["CLI Functions"]
Scenario Type: Happy Path
Execution Type: Automation
```

**Description**

Verify `lines_read` function to read file content line by line.

**Preconditions**

- [x] surveilr binary is installed and accessible via the command line.
- [x] Test working directory is clean and writable.
- [x] All required test fixtures and SQL files are in place.

**Steps**

- [x] Create a file `out.txt`.
- [x] Execute `surveilr shell --cmd "select * from lines_read('out.txt');"`.

**Expected Results**

- [x] File lines are correctly returned as table rows.

##### Evidence

@id SURVEILR-REGRESSION-007

```yaml HFM
cycle: 3.50.0
cycle-date: 05-09-2026
severity: Low
assignee: Ann Jose
status: passed
```

---

#### vsv functions

@id SURVEILR-REGRESSION-008

```yaml HFM
requirementID: REQ-SUR-001
Priority: Medium
Tags: ["CLI Functions"]
Scenario Type: Happy Path
Execution Type: Automation
```

**Description**

Verify VSV extension for reading custom separated values.

**Preconditions**

- [x] surveilr binary is installed and accessible via the command line.
- [x] Test working directory is clean and writable.
- [x] All required test fixtures and SQL files are in place.

**Steps**

- [x] Create virtual table using `vsv` module for a `.psv` file.
- [x] Select from the virtual table.

**Expected Results**

- [x] Data is correctly parsed from the pipe-separated file.

##### Evidence

@id SURVEILR-REGRESSION-008

```yaml HFM
cycle: 3.50.0
cycle-date: 05-09-2026
severity: Low
assignee: Ann Jose
status: passed
```

---

#### web-ui server availability

@id SURVEILR-REGRESSION-009

```yaml HFM
requirementID: REQ-SUR-001
Priority: High
Tags: ["Web UI"]
Scenario Type: Happy Path
Execution Type: Automation
```

**Description**

Verify that `surveilr web-ui` starts a server on a specific port.

**Preconditions**

- [x] surveilr binary is installed and accessible via the command line.
- [x] Test working directory is clean and writable.
- [x] All required test fixtures and SQL files are in place.

**Steps**

- [x] Execute `surveilr web-ui -p 7777`.
- [x] Attempt to fetch from `localhost:7777`.

**Expected Results**

- [x] Server responds successfully.

##### Evidence

@id SURVEILR-REGRESSION-009

```yaml HFM
cycle: 3.50.0
cycle-date: 05-09-2026
severity: Low
assignee: Ann Jose
status: passed
```

---

#### web-ui server using just surveilr

@id SURVEILR-REGRESSION-010

```yaml HFM
requirementID: REQ-SUR-001
Priority: High
Tags: ["Web UI"]
Scenario Type: Happy Path
Execution Type: Automation
```

**Description**

Verify `surveilr web-ui` without browser open flag.

**Preconditions**

- [x] surveilr binary is installed and accessible via the command line.
- [x] Test working directory is clean and writable.
- [x] All required test fixtures and SQL files are in place.

**Steps**

- [x] Execute `surveilr web-ui -p 5000`.
- [x] Check port availability.

**Expected Results**

- [x] Server starts and is accessible.

##### Evidence

@id SURVEILR-REGRESSION-010

```yaml HFM
cycle: 3.50.0
cycle-date: 05-09-2026
severity: Low
assignee: Ann Jose
status: passed
```

---

#### set env variables with credentials command

@id SURVEILR-REGRESSION-011

```yaml HFM
requirementID: REQ-SUR-001
Priority: Medium
Tags: ["Admin"]
Scenario Type: Happy Path
Execution Type: Automation
```

**Description**

Verify `admin credentials` command generates environment variables.

**Preconditions**

- [x] surveilr binary is installed and accessible via the command line.
- [x] Test working directory is clean and writable.
- [x] All required test fixtures and SQL files are in place.

**Steps**

- [x] Execute `surveilr admin credentials microsoft-365 -i <id> -s <secret> --env`.

**Expected Results**

- [x] Correct `MICROSOFT_365_CLIENT_ID` and `SECRET` environment variables are printed.

##### Evidence

@id SURVEILR-REGRESSION-011

```yaml HFM
cycle: 3.50.0
cycle-date: 05-09-2026
severity: Low
assignee: Ann Jose
status: passed
```

---

#### initialize empty rssd

@id SURVEILR-REGRESSION-012

```yaml HFM
requirementID: REQ-SUR-001
Priority: Critical
Tags: ["Admin"]
Scenario Type: Happy Path
Execution Type: Automation
```

**Description**

Verify `admin init` creates and initializes an RSSD.

**Preconditions**

- [x] surveilr binary is installed and accessible via the command line.
- [x] Test working directory is clean and writable.
- [x] All required test fixtures and SQL files are in place.

**Steps**

- [x] Execute `surveilr admin init -d <db-path>`.
- [x] Execute `surveilr admin init -d <db-path> -r --with-device`.

**Expected Results**

- [x] Database file is created.
- [x] Device table state is "SINGLETON".

##### Evidence

@id SURVEILR-REGRESSION-012

```yaml HFM
cycle: 3.50.0
cycle-date: 05-09-2026
severity: Low
assignee: Ann Jose
status: passed
```

---

#### merge RSSDs

@id SURVEILR-REGRESSION-013

```yaml HFM
requirementID: REQ-SUR-001
Priority: High
Tags: ["Admin"]
Scenario Type: Happy Path
Execution Type: Automation
```

**Description**

Verify `admin merge` functionality to aggregate RSSDs.

**Preconditions**

- [x] surveilr binary is installed and accessible via the command line.
- [x] Test working directory is clean and writable.
- [x] All required test fixtures and SQL files are in place.

**Steps**

- [x] Execute `surveilr admin merge -d <aggregated-db-path>`.

**Expected Results**

- [x] Aggregated database file is created.

##### Evidence

@id SURVEILR-REGRESSION-013

```yaml HFM
cycle: 3.50.0
cycle-date: 05-09-2026
severity: Low
assignee: Ann Jose
status: passed
```

---

#### surveilr doctor

@id SURVEILR-REGRESSION-014

```yaml HFM
requirementID: REQ-SUR-001
Priority: High
Tags: ["Doctor"]
Scenario Type: Happy Path
Execution Type: Automation
```

**Description**

Verify `doctor` command for system diagnostics.

**Preconditions**

- [x] surveilr binary is installed and accessible via the command line.
- [x] Test working directory is clean and writable.
- [x] All required test fixtures and SQL files are in place.

**Steps**

- [x] Execute `surveilr doctor -d <db-path> --json`.
- [x] Verify output contains versions, extensions, and environment variables.

**Expected Results**

- [x] Diagnostics JSON is valid and contains expected keys.

##### Evidence

@id SURVEILR-REGRESSION-014

```yaml HFM
cycle: 3.50.0
cycle-date: 05-09-2026
severity: Low
assignee: Ann Jose
status: passed
```

---

#### file ingestion - dry run and stats

@id SURVEILR-REGRESSION-015

```yaml HFM
requirementID: REQ-SUR-001
Priority: Critical
Tags: ["Ingest"]
Scenario Type: Happy Path
Execution Type: Automation
```

**Description**

Verify file ingestion dry-run and statistics output.

**Preconditions**

- [x] surveilr binary is installed and accessible via the command line.
- [x] Test working directory is clean and writable.
- [x] All required test fixtures and SQL files are in place.

**Steps**

- [x] Execute `surveilr ingest files -d <db-path> -r <dir> --dry-run`.
- [x] Execute `surveilr ingest files -d <db-path> -r <dir> --stats`.
- [x] Execute `surveilr ingest files -d <db-path> -r <dir> --stats-json`.

**Expected Results**

- [x] Dry-run does not modify the database.
- [x] Stats flags produce valid output.

##### Evidence

@id SURVEILR-REGRESSION-015

```yaml HFM
cycle: 3.50.0
cycle-date: 05-09-2026
severity: Low
assignee: Ann Jose
status: passed
```

---

#### capturable executables

@id SURVEILR-REGRESSION-016

```yaml HFM
requirementID: REQ-SUR-001
Priority: High
Tags: ["Ingest"]
Scenario Type: Happy Path
Execution Type: Automation
```

**Description**

Verify capture of executable output during ingestion.

**Preconditions**

- [x] surveilr binary is installed and accessible via the command line.
- [x] Test working directory is clean and writable.
- [x] All required test fixtures and SQL files are in place.

**Steps**

- [x] Execute `surveilr capturable-exec test file -f <script>`.
- [x] Execute `surveilr ingest files -d <db-path> -r <dir>` where dir contains `.surveilr[json].sh`.

**Expected Results**

- [x] Executable output is captured and stored in `uniform_resource`.

##### Evidence

@id SURVEILR-REGRESSION-016

```yaml HFM
cycle: 3.50.0
cycle-date: 05-09-2026
severity: Low
assignee: Ann Jose
status: passed
```

---

#### task ingestion # SKIP

@id SURVEILR-REGRESSION-017

```yaml HFM
requirementID: REQ-SUR-001
Priority: Medium
Tags: ["Ingest"]
Scenario Type: Happy Path
Execution Type: Automation
```

**Description**

Verify ingestion of tasks via JSONL.

**Preconditions**

- [x] surveilr binary is installed and accessible via the command line.
- [x] Test working directory is clean and writable.
- [x] All required test fixtures and SQL files are in place.

**Steps**

- [x] Cat JSONL file into `surveilr ingest tasks -d <db-path> --stdin`.

**Expected Results**

- [x] Tasks are stored in `uniform_resource` with content and digests.

##### Evidence

@id SURVEILR-REGRESSION-017

```yaml HFM
cycle: 3.50.0
cycle-date: 05-09-2026
severity: Low
assignee: Ann Jose
status: passed
```

---

#### file ingestion

@id SURVEILR-REGRESSION-018

```yaml HFM
requirementID: REQ-SUR-001
Priority: Critical
Tags: ["Ingest"]
Scenario Type: Happy Path
Execution Type: Automation
```

**Description**

Verify deep file ingestion from directories and zip archives.

**Preconditions**

- [x] surveilr binary is installed and accessible via the command line.
- [x] Test working directory is clean and writable.
- [x] All required test fixtures and SQL files are in place.

**Steps**

- [x] Unzip sample data.
- [x] Execute `surveilr ingest files -d <db-path> -r <dir>`.
- [x] Verify `uniform_resource_graph` and `uniform_resource_transform` tables.

**Expected Results**

- [x] Files are ingested and indexed in the graph.

##### Evidence

@id SURVEILR-REGRESSION-018

```yaml HFM
cycle: 3.50.0
cycle-date: 05-09-2026
severity: Low
assignee: Ann Jose
status: passed
```

---

#### multitenancy file ingestion

@id SURVEILR-REGRESSION-019

```yaml HFM
requirementID: REQ-SUR-001
Priority: High
Tags: ["Ingest"]
Scenario Type: Happy Path
Execution Type: Automation
```

**Description**

Verify file ingestion with tenant metadata.

**Preconditions**

- [x] surveilr binary is installed and accessible via the command line.
- [x] Test working directory is clean and writable.
- [x] All required test fixtures and SQL files are in place.

**Steps**

- [x] Execute `surveilr ingest files -d <db-path> -r <dir> --tenant-id=<id> --tenant-name=<name>`.

**Expected Results**

- [x] Organization and party tables reflect the tenant metadata.

##### Evidence

@id SURVEILR-REGRESSION-019

```yaml HFM
cycle: 3.50.0
cycle-date: 05-09-2026
severity: Low
assignee: Ann Jose
status: passed
```

---

#### csv auto transformation

@id SURVEILR-REGRESSION-020

```yaml HFM
requirementID: REQ-SUR-001
Priority: High
Tags: ["Ingest"]
Scenario Type: Happy Path
Execution Type: Automation
```

**Description**

Verify automatic CSV to SQLite table transformation.

**Preconditions**

- [x] surveilr binary is installed and accessible via the command line.
- [x] Test working directory is clean and writable.
- [x] All required test fixtures and SQL files are in place.

**Steps**

- [x] Execute `surveilr ingest files -d <db-path> -r <dir> --csv-transform-auto`.

**Expected Results**

- [x] CSV data is available in `uniform_resource_...` tables.

##### Evidence

@id SURVEILR-REGRESSION-020

```yaml HFM
cycle: 3.50.0
cycle-date: 05-09-2026
severity: Low
assignee: Ann Jose
status: passed
```

---

#### orchestration and transformations

@id SURVEILR-REGRESSION-021

```yaml HFM
requirementID: REQ-SUR-001
Priority: High
Tags: ["Orchestration"]
Scenario Type: Happy Path
Execution Type: Automation
```

**Description**

Verify manual/automatic orchestration of HTML and XML files.

**Preconditions**

- [x] surveilr binary is installed and accessible via the command line.
- [x] Test working directory is clean and writable.
- [x] All required test fixtures and SQL files are in place.

**Steps**

- [x] Execute `surveilr orchestrate -d <db-path> transform-html -c "selector"`.
- [x] Verify XML auto-transform nature.

**Expected Results**

- [x] Transformations are stored in `uniform_resource_transform`.

##### Evidence

@id SURVEILR-REGRESSION-021

```yaml HFM
cycle: 3.50.0
cycle-date: 05-09-2026
severity: Low
assignee: Ann Jose
status: passed
```

---

#### shell command - comprehensive tests

@id SURVEILR-REGRESSION-022

```yaml HFM
requirementID: REQ-SUR-001
Priority: High
Tags: ["Shell"]
Scenario Type: Happy Path
Execution Type: Automation
```

**Description**

Verify shell execution with various outputs and engines.

**Steps**

- [x] Execute `surveilr shell -d <db-path> <sql-file>`.
- [x] Execute with `--output json` and `--output table`.
- [x] Execute with `--engine duckdb`.

**Expected Results**

- [x] SQL executes successfully across both engines.

##### Evidence

@id SURVEILR-REGRESSION-022

```yaml HFM
cycle: 3.50.0
cycle-date: 05-09-2026
severity: Low
assignee: Ann Jose
status: passed
```

---

#### shell command - SQL comment parsing tests

@id SURVEILR-REGRESSION-023

```yaml HFM
requirementID: REQ-SUR-001
Priority: Medium
Tags: ["Shell"]
Scenario Type: Edge Case
Execution Type: Automation
```

**Description**

Verify robust handling of SQL comments and string literals containing semicolons.

**Preconditions**

- [x] surveilr binary is installed and accessible via the command line.
- [x] Test working directory is clean and writable.
- [x] All required test fixtures and SQL files are in place.

**Steps**

- [x] Execute shell with SQL files containing large header comments and semicolons in comments/strings using both Rusqlite and DuckDB.

**Expected Results**

- [x] Commands execute without syntax errors.

##### Evidence

@id SURVEILR-REGRESSION-023

```yaml HFM
cycle: 3.50.0
cycle-date: 05-09-2026
severity: Low
assignee: Ann Jose
status: passed
```

---

#### IMAP Ingestion - Comprehensive Tests

@id SURVEILR-REGRESSION-024

```yaml HFM
requirementID: REQ-SUR-001
Priority: High
Tags: ["IMAP"]
Scenario Type: Happy Path
Execution Type: Automation
```

**Description**

Verify IMAP email ingestion with filtering and batching.

**Preconditions**

- [x] surveilr binary is installed and accessible via the command line.
- [x] Test working directory is clean and writable.
- [x] All required test fixtures and SQL files are in place.

**Steps**

- [x] Execute `surveilr ingest imap -d <db-path> ... --status all --batch-size 20`.
- [x] Test status filtering (unread, read, starred).
- [x] Test content filtering (subject, from, to).

**Expected Results**

- [x] Emails and folders are correctly stored in IMAP session tables.

##### Evidence

@id SURVEILR-REGRESSION-024

```yaml HFM
cycle: 3.50.0
cycle-date: 05-09-2026
severity: Low
assignee: Ann Jose
status: passed
```

---

#### IMAP Attachment Extraction Tests

@id SURVEILR-REGRESSION-025

```yaml HFM
requirementID: REQ-SUR-001
Priority: High
Tags: ["IMAP"]
Scenario Type: Happy Path
Execution Type: Automation
```

**Description**

Verify extraction of email attachments during IMAP ingestion.

**Preconditions**

- [x] surveilr binary is installed and accessible via the command line.
- [x] Test working directory is clean and writable.
- [x] All required test fixtures and SQL files are in place.

**Steps**

- [x] Execute IMAP ingestion with `--extract-attachments yes`.
- [x] Execute IMAP ingestion with `--extract-attachments uniform-resource`.

**Expected Results**

- [x] Attachments are stored in `ur_ingest_session_attachment` and `uniform_resource`.

##### Evidence

@id SURVEILR-REGRESSION-025

```yaml HFM
cycle: 3.50.0
cycle-date: 05-09-2026
severity: Low
assignee: Ann Jose
status: passed
```

---

#### IMAP Error Handling Tests

@id SURVEILR-REGRESSION-026

```yaml HFM
requirementID: REQ-SUR-001
Priority: Medium
Tags: ["IMAP"]
Scenario Type: Negative
Execution Type: Automation
```

**Description**

Verify graceful handling of invalid IMAP server/credentials.

**Preconditions**

- [x] surveilr binary is installed and accessible via the command line.
- [x] Test working directory is clean and writable.
- [x] All required test fixtures and SQL files are in place.

**Steps**

- [x] Attempt ingestion with invalid server address.
- [x] Attempt ingestion with wrong password.

**Expected Results**

- [x] Command returns non-zero code or handles error without crashing.

##### Evidence

@id SURVEILR-REGRESSION-026

```yaml HFM
cycle: 3.50.0
cycle-date: 05-09-2026
severity: Low
assignee: Ann Jose
status: passed
```

---

#### IMAP Gmail-Specific Tests

@id SURVEILR-REGRESSION-027

```yaml HFM
requirementID: REQ-SUR-001
Priority: Medium
Tags: ["IMAP"]
Scenario Type: Happy Path
Execution Type: Automation
```

**Description**

Verify ingestion from Gmail-specific folders.

**Preconditions**

- [x] surveilr binary is installed and accessible via the command line.
- [x] Test working directory is clean and writable.
- [x] All required test fixtures and SQL files are in place.

**Steps**

- [x] Ingest from `[Gmail]/All Mail`.
- [x] Ingest from `[Gmail]/Sent Mail`.

**Expected Results**

- [x] Gmail folders are successfully accessed and ingested.

##### Evidence

@id SURVEILR-REGRESSION-027

```yaml HFM
cycle: 3.50.0
cycle-date: 05-09-2026
severity: Low
assignee: Ann Jose
status: passed
```

---

#### Cleanup - Remove test databases

@id SURVEILR-REGRESSION-028

```yaml HFM
requirementID: REQ-SUR-001
Priority: Low
Tags: ["Cleanup"]
Scenario Type: Happy Path
Execution Type: Automation
```

**Description**

Verification of environment cleanup.

**Preconditions**

- [x] surveilr binary is installed and accessible via the command line.
- [x] Test working directory is clean and writable.
- [x] All required test fixtures and SQL files are in place.

**Steps**

- [x] Remove temporary RSSD files used during IMAP tests.

**Expected Results**

- [x] Files system is clean.

##### Evidence

@id SURVEILR-REGRESSION-028

```yaml HFM
cycle: 3.50.0
cycle-date: 05-09-2026
severity: Low
assignee: Ann Jose
status: passed
```
