use indoc::indoc;
use std::collections::HashMap;
use tracing::{info, warn};

pub fn ensure_schema_compatibility(conn: &rusqlite::Connection) -> anyhow::Result<()> {
    let expected_schemas = [
        ("ur_ingest_session_plm_acct_project_issue", vec![
            ("elaboration", "TEXT"), 
            // Add any other columns that might be missing in older versions
        ]),
        // Add other tables that might need schema updates
    ];
    
    for (table_name, expected_columns) in expected_schemas.iter() {
        let table_exists: bool = conn.prepare(&format!(
            "SELECT name FROM sqlite_master WHERE type='table' AND name='{}'",
            table_name
        ))?.exists([])?;
        
        if !table_exists {
            continue;
        }
        
        let mut stmt = conn.prepare(&format!("PRAGMA table_info({})", table_name))?;
        let existing_columns: HashMap<String, String> = stmt.query_map([], |row| {
            let name: String = row.get(1)?;
            let col_type: String = row.get(2)?;
            Ok((name, col_type))
        })?.collect::<Result<Vec<_>, _>>()?.into_iter().collect();
        
        for (col_name, col_type) in expected_columns {
            if !existing_columns.contains_key(*col_name) {
                info!("Adding missing column '{}' to table '{}'", col_name, table_name);
                
                let alter_sql = format!(
                    "ALTER TABLE {} ADD COLUMN {} {}",
                    table_name, col_name, col_type
                );
                
                match conn.execute(&alter_sql, []) {
                    Ok(_) => info!("Column added successfully"),
                    Err(e) => {
                        warn!("Warning: Error adding column: {}", e);
                    }
                }
            }
        }
    }
    
    Ok(())
}

// separate the SQL from the execute so we can use it in logging, errors, etc.
pub const INS_UR_INGEST_SESSION_SQL: &str = indoc! {"
    INSERT INTO ur_ingest_session (
        ur_ingest_session_id, 
        device_id, 
        behavior_id, 
        behavior_json, 
        session_agent, 
        ingest_started_at,
        created_at
    ) VALUES (
        ulid(), 
        ?, 
        ?, 
        ?, 
        ?, 
        CURRENT_TIMESTAMP,
        datetime('now', substr(strftime('%f', 'now'), 4))
    ) RETURNING ur_ingest_session_id"};

pub const INS_UR_INGEST_SESSION_FINISH_SQL: &str = indoc! {"
UPDATE ur_ingest_session
SET ingest_finished_at = CURRENT_TIMESTAMP,
    elaboration = COALESCE(?2, NULL)
WHERE ur_ingest_session_id = ?1;
"};

pub const INS_UR_ISFSP_SQL: &str = indoc! {"
        INSERT INTO ur_ingest_session_fs_path (ur_ingest_session_fs_path_id, ingest_session_id, root_path) 
                                  VALUES (ulid(), ?, ?) RETURNING ur_ingest_session_fs_path_id"};

// in INS_UR_SQL the `DO UPDATE SET size_bytes = EXCLUDED.size_bytes` is a workaround to allow RETURNING uniform_resource_id when the row already exists
pub const INS_UR_SQL: &str = indoc! {"
        INSERT INTO uniform_resource (uniform_resource_id, device_id, ingest_session_id, ingest_fs_path_id, uri, nature, content, content_digest, size_bytes, last_modified_at, content_fm_body_attrs, frontmatter, ingest_session_imap_acct_folder_message, ingest_issue_acct_project_id)
                              VALUES (ulid(), ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?) 
                         ON CONFLICT (device_id, content_digest, uri, size_bytes) 
                           DO UPDATE SET 
                                size_bytes = EXCLUDED.size_bytes,
                                last_modified_at = EXCLUDED.last_modified_at,
                                updated_at = CURRENT_TIMESTAMP,
                                updated_by = 'UNKNOWN'
                           RETURNING uniform_resource_id"};

pub const INS_UR_TRANSFORM_SQL: &str = indoc! {"
        INSERT INTO uniform_resource_transform (uniform_resource_transform_id, uniform_resource_id, uri, nature, content_digest, content, size_bytes, elaboration)
                                        VALUES (ulid(), ?, ?, ?, ?, ?, ?, ?) 
                                   ON CONFLICT (uniform_resource_id, content_digest, nature, size_bytes) 
                                 DO UPDATE SET size_bytes = EXCLUDED.size_bytes
                                     RETURNING uniform_resource_transform_id"};

pub const INS_UR_ISFSP_ENTRY_SQL: &str = indoc! {"
        INSERT INTO ur_ingest_session_fs_path_entry (ur_ingest_session_fs_path_entry_id, ingest_session_id, ingest_fs_path_id, uniform_resource_id, file_path_abs, file_path_rel_parent, file_path_rel, file_basename, file_extn, ur_status, ur_diagnostics, captured_executable) 
                                           VALUES (ulid(), ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"};

pub const INS_UR_IS_TASK_SQL: &str = indoc! {"
        INSERT INTO ur_ingest_session_task (ur_ingest_session_task_id, ingest_session_id, uniform_resource_id, captured_executable, ur_status, ur_diagnostics) 
                                            VALUES (ulid(), ?, ?, ?, ?, ?)"};

pub const INS_UR_INGEST_SESSION_IMAP_ACCT: &str = indoc! {"
INSERT INTO ur_ingest_session_imap_account (ur_ingest_session_imap_account_id, ingest_session_id, email, password, host, elaboration, created_at, created_by) 
VALUES (ulid(), ?, ?, ?, ?, '{}', CURRENT_TIMESTAMP, 'system') 
ON CONFLICT (ingest_session_id, email) 
DO UPDATE SET password = EXCLUDED.password, host = EXCLUDED.host 
RETURNING ur_ingest_session_imap_account_id;"};

pub const INS_UR_INGEST_SESSION_IMAP_ACCT_FOLDER: &str = indoc! {"INSERT INTO ur_ingest_session_imap_acct_folder (ur_ingest_session_imap_acct_folder_id, ingest_session_id, ingest_account_id, folder_name, elaboration, created_at, created_by)
VALUES (ulid(), ?, ?, ?, ?, CURRENT_TIMESTAMP, 'system') 
ON CONFLICT (ingest_account_id, folder_name) 
DO UPDATE SET created_at = EXCLUDED.created_at RETURNING ur_ingest_session_imap_acct_folder_id;"};

pub const INS_UR_INGEST_SESSION_IMAP_ACCT_FOLDER_MESSAGE: &str = indoc! {"
INSERT INTO ur_ingest_session_imap_acct_folder_message (
    ur_ingest_session_imap_acct_folder_message_id, 
    ingest_session_id, 
    ingest_imap_acct_folder_id, 
    message, 
    message_id,
    subject,
    'from',
    cc,
    bcc,
    email_references,
    status,
    date,
    created_at, 
    created_by
)
VALUES (
    ulid(), ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, CURRENT_TIMESTAMP, 'system'
) 
ON CONFLICT (message, message_id)
DO UPDATE SET 
    ingest_session_id = EXCLUDED.ingest_session_id,
    ingest_imap_acct_folder_id = EXCLUDED.ingest_imap_acct_folder_id
RETURNING ur_ingest_session_imap_acct_folder_message_id;
"};

pub const INS_UR_INGEST_SESSION_PLM_ACCOUNT_SQL: &str = indoc! {"
    INSERT INTO ur_ingest_session_plm_account (
        ur_ingest_session_plm_account_id, 
        ingest_session_id, 
        provider, 
        org_name, 
        created_at, 
        created_by, 
        updated_at, 
        updated_by, 
        deleted_at, 
        deleted_by, 
        activity_log, 
        elaboration
    ) VALUES (
        ulid(), 
        ?, 
        ?,
        ?, 
        CURRENT_TIMESTAMP,
        'UNKNOWN',  
        NULL, 
        NULL,
        NULL,
        NULL,
        NULL,
        NULL
    ) ON CONFLICT (provider, org_name) 
      DO UPDATE SET 
          provider = EXCLUDED.provider, 
          updated_at = CURRENT_TIMESTAMP
      RETURNING ur_ingest_session_plm_account_id"};

pub const INS_UR_INGEST_SESSION_ISSUE_PLM_PROJECT_SQL: &str = indoc! {"
      INSERT INTO ur_ingest_session_plm_acct_project (
          ur_ingest_session_plm_acct_project_id,
          ingest_session_id,
          ingest_account_id,
          parent_project_id,
          name,
          description,
          elaboration,
          created_at,
          created_by,
          updated_at,
          updated_by,
          deleted_at,
          deleted_by,
          activity_log
      ) VALUES (
          ulid(),
          ?, 
          ?,  
          ?,  
          ?, 
          ?, 
          ?,  
          CURRENT_TIMESTAMP, 
          'UNKNOWN',        
          NULL, 
          NULL,           
          NULL,
          NULL,
          NULL 
      ) ON CONFLICT (name, description)
        DO UPDATE SET 
            ingest_account_id = EXCLUDED.ingest_account_id,
            parent_project_id = EXCLUDED.parent_project_id,
            description = EXCLUDED.description,
            elaboration = EXCLUDED.elaboration,
            updated_at = CURRENT_TIMESTAMP
        RETURNING ur_ingest_session_plm_acct_project_id"};

pub const INS_UR_INGEST_SESSION_ISSUE_ACCT_PROJECT_ISSUE_SQL: &str = indoc! {"
        INSERT INTO ur_ingest_session_plm_acct_project_issue (
            ur_ingest_session_plm_acct_project_issue_id,
            ingest_session_id,
            ur_ingest_session_plm_acct_project_id,
            uniform_resource_id,
            issue_id,
            parent_issue_id,
            title,
            body,
            state,
            assigned_to,
            url,
            user,
            issue_number,
            closed_at,
            created_at,
            updated_at,
            issue_type_id,
            time_estimate,
            aggregate_time_estimate,
            time_original_estimate,
            time_spent,
            aggregate_time_spent,
            aggregate_time_original_estimate,
            current_progress,
            workratio,
            total_progress,
            resolution_name,
            resolution_date,
            parent_issue_id,
            elaboration,
            created_by,
            updated_by,
            deleted_at,
            deleted_by,
            activity_log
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
            ?,
            ?,
            ?,
            'UNKNOWN',  
            NULL,       
            NULL,       
            NULL,       
            NULL
        ) ON CONFLICT (title, issue_id, state, assigned_to)
          DO UPDATE SET 
              updated_at = CURRENT_TIMESTAMP,
              url = EXCLUDED.url,
              body = EXCLUDED.body,
              user = EXCLUDED.user,
              closed_at = EXCLUDED.closed_at
          RETURNING ur_ingest_session_plm_acct_project_issue_id"};

pub const INS_UR_INGEST_SESSION_PLM_ACCT_LABEL_SQL: &str = indoc! {"
    INSERT INTO ur_ingest_session_plm_acct_label (
        ur_ingest_session_plm_acct_label_id,
        ur_ingest_session_plm_acct_project_id,
        ur_ingest_session_plm_acct_project_issue_id,
        label,
        elaboration,
        created_at,
        created_by,
        updated_at,
        updated_by,
        deleted_at,
        deleted_by,
        activity_log
    ) VALUES (
        ulid(),
        ?,  
        ?,  
        ?,  
        ?,  
        CURRENT_TIMESTAMP,
        'UNKNOWN',
        NULL,       
        NULL,
        NULL,
        NULL,
        NULL 
    ) RETURNING ur_ingest_session_plm_acct_label_id"};

pub const INS_UR_INGEST_SESSION_PLM_MILESTONE_SQL: &str = indoc! {"
    INSERT INTO ur_ingest_session_plm_milestone (
        ur_ingest_session_plm_milestone_id,
        ur_ingest_session_plm_acct_project_id,
        title,
        milestone_id,
        url,
        html_url,
        open_issues,
        closed_issues,
        due_on,
        closed_at,
        elaboration,
        created_at,
        created_by,
        updated_at,
        updated_by,
        deleted_at,
        deleted_by,
        activity_log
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
        'UNKNOWN',
        NULL,
        NULL,
        NULL,
        NULL,
        NULL
    ) RETURNING ur_ingest_session_plm_milestone_id"};

pub const INS_UR_INGEST_SESSION_PLM_ACCT_RELATIONSHIP_SQL: &str = indoc! {"
    INSERT INTO ur_ingest_session_plm_acct_relationship (
        ur_ingest_session_plm_acct_relationship_id,
        ur_ingest_session_plm_acct_project_id_prime,
        ur_ingest_session_plm_acct_project_id_related,
        ur_ingest_session_plm_acct_project_issue_id_prime,
        ur_ingest_session_plm_acct_project_issue_id_related,
        relationship,
        elaboration,
        created_at,
        created_by,
        updated_at,
        updated_by,
        deleted_at,
        deleted_by,
        activity_log
    ) VALUES (
        ulid(),
        ?,
        ?,
        ?,
        ?,
        ?,
        ?,
        CURRENT_TIMESTAMP,
        'UNKNOWN',
        NULL,
        NULL,
        NULL,
        NULL,
        NULL
    ) RETURNING ur_ingest_session_plm_acct_relationship_id"};

pub const INS_UR_INGEST_SESSION_PLM_USER: &str = indoc! {"
    INSERT INTO ur_ingest_session_plm_user (
        ur_ingest_session_plm_user_id,
        user_id,
        login,
        email,
        name,
        url,
        created_at, 
        created_by
    ) VALUES (
        ulid(),
        ?, 
        ?,  
        ?,  
        ?,
        ?,
        CURRENT_TIMESTAMP,
        'system'
    ) ON CONFLICT (user_id, login)
      DO UPDATE SET 
          updated_at = CURRENT_TIMESTAMP
      RETURNING ur_ingest_session_plm_user_id"};

pub const INS_UR_INGEST_SESSION_PLM_COMMENT: &str = indoc! {"
      INSERT INTO ur_ingest_session_plm_comment (
          ur_ingest_session_plm_comment_id,
          ur_ingest_session_plm_acct_project_issue_id,
          comment_id,
          node_id,
          url,
          body,
          body_text,
          body_html,
          user,
          created_at, 
          created_by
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
          CURRENT_TIMESTAMP,
          'system'
      ) ON CONFLICT (comment_id, url, body)
        DO UPDATE SET 
            updated_at = EXCLUDED.updated_at
        RETURNING ur_ingest_session_plm_comment_id"};

pub const INS_UR_INGEST_SESSION_PLM_REACTION_SQL: &str = indoc! {"
        INSERT INTO ur_ingest_session_plm_reaction (
            ur_ingest_session_plm_reaction_id,
            reaction_id,
            reaction_type
        ) VALUES (
            ulid(),  -- This function needs to be defined in your SQL context or application logic.
            ?,       -- Placeholder for reaction_id.
            ?        -- Placeholder for reaction_type.
        ) ON CONFLICT (reaction_type)
        DO UPDATE SET 
            updated_at = CURRENT_TIMESTAMP
        RETURNING ur_ingest_session_plm_reaction_id
    "};

pub const INS_UR_INGEST_SESSION_PLM_ISSUE_REACTION_SQL: &str = indoc! {"
        INSERT INTO ur_ingest_session_plm_issue_reaction (
            ur_ingest_session_plm_issue_reaction_id,
            ur_ingest_plm_issue_id,
            ur_ingest_plm_reaction_id,
            count
        ) VALUES (
            ulid(),
            ?, 
            ?,  
            ?
        ) ON CONFLICT (ur_ingest_plm_issue_id, ur_ingest_plm_reaction_id)
          DO UPDATE SET 
              count = ur_ingest_session_plm_issue_reaction.count + EXCLUDED.count
          RETURNING ur_ingest_session_plm_issue_reaction_id
    "};

pub const INS_UR_INGEST_SESSION_PLM_ISSUE_TYPE_SQL: &str = indoc! {"
        INSERT INTO ur_ingest_session_plm_issue_type (
            ur_ingest_session_plm_issue_type_id,
            avatar_id,
            description,
            icon_url,
            id,
            name,
            subtask,
            url
        ) VALUES (
            ulid(),
            ?, 
            ?,  
            ?,
            ?,
            ?,
            ?,
            ?
        ) ON CONFLICT (id, name)
          DO UPDATE SET 
              url = EXCLUDED.url
          RETURNING ur_ingest_session_plm_issue_type_id
    "};

pub const UR_INGEST_ATTACHMENT_SQL: &str = indoc! {"
        INSERT INTO ur_ingest_session_attachment (ur_ingest_session_attachment_id, uniform_resource_id, name, uri, content, nature, size, checksum, elaboration)
                                        VALUES (ulid(), ?, ?, ?, ?, ?, ?, ?, ?) 
                                   ON CONFLICT (uniform_resource_id, checksum, nature, size) 
                                 DO UPDATE SET size = EXCLUDED.size
                                     RETURNING ur_ingest_session_attachment_id"};

pub const PARTY_INS_SQL: &str = indoc! {"
INSERT INTO party (
    party_id,
    party_type_id,
    party_name
) VALUES (
    ?,
    ?, 
    ?
)
RETURNING party_id
"};

pub const ORGANIZATION_INS_SQL: &str = indoc! {"
INSERT INTO organization (
    organization_id,
    name,
    party_id,
    license,
    registration_date
) VALUES (
    ulid(), 
    ?,
    ?,
    ?,
    CURRENT_TIMESTAMP
)
RETURNING organization_id
"};

pub const DEVICE_PARTY_INS_SQL: &str = indoc! {"
INSERT INTO device_party_relationship (
    device_party_relationship_id,
    device_id,
    party_id
) VALUES (
    ulid(),
    ?, 
    ? 
) ON CONFLICT (device_id, party_id)
DO UPDATE SET 
updated_at = CURRENT_TIMESTAMP
RETURNING device_party_relationship_id
"};

pub const UR_GRAPH_EDGE_INS_SQL: &str = indoc! {"
INSERT INTO uniform_resource_edge (
    graph_name,
    nature,
    node_id,
    uniform_resource_id,
    elaboration
) VALUES (
    ?, 
    ?,
    ?,
    ?,
    ?
) ON CONFLICT (graph_name, nature, node_id, uniform_resource_id)
    DO UPDATE SET 
    elaboration = EXCLUDED.elaboration;
"};

pub const UR_GRAPH_NODE_INS_SQL: &str = indoc! {"
INSERT INTO uniform_resource_graph (
    name,
    elaboration
) VALUES (
    ?,
    ?
);
"};
