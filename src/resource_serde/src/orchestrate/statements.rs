#![allow(dead_code)]
use indoc::indoc;

pub const INS_ORCHESTRATION_SESSION_SQL: &str = indoc! {"
INSERT INTO orchestration_session (
    orchestration_session_id, 
    device_id, 
    orchestration_nature_id, 
    version, 
    orch_started_at, 
    elaboration, 
    args_json, 
    diagnostics_json, 
    diagnostics_md
) VALUES (
    ulid(), 
    ?, 
    ?, 
    ?, 
    CURRENT_TIMESTAMP, 
    ?, 
    ?, 
    ?, 
    ?
) RETURNING orchestration_session_id;
"};

pub const INS_ORCHESTRATION_SESSION_FINISH_SQL: &str = indoc! {"
UPDATE orchestration_session
SET 
    orch_finished_at = CURRENT_TIMESTAMP,
    elaboration = COALESCE(?, elaboration)
WHERE orchestration_session_id = ?;
"};

pub const INS_ORCHESTRATION_SESSION_ENTRY_SQL: &str = indoc! {"
INSERT INTO orchestration_session_entry (
    orchestration_session_entry_id, 
    session_id, 
    ingest_src, 
    ingest_table_name, 
    elaboration
) VALUES (
    ulid(), 
    ?, 
    ?, 
    ?, 
    ?
) RETURNING orchestration_session_entry_id;
"};

pub const INS_ORCHESTRATION_SESSION_STATE_SQL: &str = indoc! {"
INSERT INTO orchestration_session_state (
    orchestration_session_state_id, 
    session_id, 
    session_entry_id, 
    from_state, 
    to_state, 
    transition_result, 
    transition_reason, 
    transitioned_at, 
    elaboration
) VALUES (
    ulid(), 
    ?, 
    ?, 
    ?, 
    ?, 
    ?, 
    ?, 
    CURRENT_TIMESTAMP, 
    ?
) RETURNING orchestration_session_state_id;
"};

pub const INS_ORCHESTRATION_SESSION_EXEC_SQL: &str = indoc! {"
INSERT INTO orchestration_session_exec (
    orchestration_session_exec_id, 
    exec_nature, 
    session_id, 
    session_entry_id, 
    parent_exec_id, 
    namespace, 
    exec_identity, 
    exec_code, 
    exec_status,
    input_text, 
    exec_error_text, 
    output_text, 
    output_nature, 
    narrative_md, 
    elaboration
) VALUES (
    ulid(), 
    ?, 
    ?, 
    ?, 
    ?, 
    ?, 
    ?, 
    ?, 
    ?, 
    ?, 
    ?, 
    ?, 
    ?, 
    ?,
    ?
) RETURNING orchestration_session_exec_id;
"};

pub const INS_ORCHESTRATION_SESSION_ISSUE_SQL: &str = indoc! {"
INSERT INTO orchestration_session_issue (
    orchestration_session_issue_id, 
    session_id, 
    session_entry_id, 
    issue_type, 
    issue_message, 
    issue_row, 
    issue_column, 
    invalid_value, 
    remediation, 
    elaboration
) VALUES (
    ulid(), 
    ?, 
    ?, 
    ?, 
    ?, 
    ?, 
    ?, 
    ?, 
    ?, 
    ?
) RETURNING orchestration_session_issue_id;
"};

pub const INS_ORCHESTRATION_SESSION_LOG_SQL: &str = indoc! {"
INSERT INTO orchestration_session_log (
    orchestration_session_log_id, 
    category, 
    parent_exec_id, 
    content, 
    sibling_order, 
    elaboration
) VALUES (
    ulid(), 
    ?, 
    ?, 
    ?, 
    ?,
    ?
) RETURNING orchestration_session_log_id;
"};
