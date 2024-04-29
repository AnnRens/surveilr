use anyhow::{anyhow, Result};
use resource_plm::{
    PlmAuthor, PlmComment, PlmIssue, PlmIssueLabel, PlmIssueMilestone, PlmIssueType, PlmReaction,
    Project,
};
use rusqlite::params;
use sha1::{Digest, Sha1};

use crate::ingest::{shared::InsertableResource, IngestContext};

impl InsertableResource for Project {
    fn insert(
        &self,
        ingest_stmt: &mut IngestContext,
        args: Option<(String, String, String)>,
    ) -> Result<String> {
        let (ingest_session_id, acct_id, _) =
            args.expect("ingest_session_id must be passed to insert a project");

        ingest_stmt
            .ur_ingest_session_plm_acct_project_stmt
            .query_row(
                params![
                    &ingest_session_id,
                    acct_id,
                    None::<String>,
                    &self.name,
                    &self.description,
                    serde_json::to_string_pretty(&self.metadata)?
                ],
                |row| row.get(0),
            )
            .map_err(|err| anyhow!("[insert plm project: {}]", err.to_string()))
    }
}

// impl InsertableResource for Attachment {
//     fn insert(
//         &self,
//         ingest_stmt: &mut IngestContext,
//         args: Option<(String, String, String)>,
//     ) -> Result<String> {
//         let (device_id, ingest_session_id, project_id) =
//             args.expect("device_id must be passed to insert an attachment");

//         let uniform_resource_id: String = {
//             ingest_stmt.ins_ur_stmt.query_row(
//                 params![
//                     device_id,
//                     ingest_session_id,
//                     &None::<String>,
//                     &self.uri,
//                     &self.nature,
//                     &self.content,
//                     {
//                         let mut hasher = Sha1::new();
//                         hasher.update(self.content.as_bytes());
//                         format!("{:x}", hasher.finalize())
//                     },
//                     &self.content.as_bytes().len(),
//                     &None::<String>,
//                     &None::<String>, // content_fm_body_attrs
//                     &None::<String>, // frontmatter
//                     &None::<String>,
//                     project_id
//                 ],
//                 |row| row.get(0),
//             )?
//         };

//         // TODO: based on the nature, insert into uniform resource transform

//         ingest_stmt
//             .ur_ingest_session_attachment_stmt
//             .query_row(
//                 params![
//                     uniform_resource_id,
//                     &self.name,
//                     &self.uri,
//                     &self.mime_type,
//                     &self.content,
//                     &self.nature,
//                     &self.size,
//                     &self.checksum,
//                     &None::<String>
//                 ],
//                 |row| row.get(0),
//             )
//             .map_err(|err| anyhow!("[insert attachment: {}]", err.to_string()))
//     }
// }

impl InsertableResource for PlmReaction {
    fn insert(
        &self,
        ingest_stmt: &mut IngestContext,
        _args: Option<(String, String, String)>,
    ) -> Result<String> {
        ingest_stmt
            .ur_ingest_session_plm_reaction_stmt
            .query_row(params![&self.id, &self.content], |row| row.get(0))
            .map_err(|err| anyhow!("[insert plm reaction: {}]", err.to_string()))

        // ingest_stmt
        //     .ur_ingest_session_plm_select_reaction_stmt
        //     .query_row(params![&self.content], |row| row.get(0))
        // .map_err(|err| anyhow!("[select plm reaction id: {}]", err.to_string()))
    }
}

impl InsertableResource for PlmAuthor {
    fn insert(
        &self,
        ingest_stmt: &mut IngestContext,
        _args: Option<(String, String, String)>,
    ) -> Result<String> {
        ingest_stmt
            .ur_ingest_session_plm_user_stmt
            .query_row(
                params![&self.id, &self.login, &self.email, &self.name, &self.url],
                |row| row.get(0),
            )
            .map_err(|err| anyhow!("[insert plm author: {}]", err.to_string()))
    }
}

impl InsertableResource for PlmComment {
    fn insert(
        &self,
        ingest_stmt: &mut IngestContext,
        args: Option<(String, String, String)>,
    ) -> Result<String> {
        let (issue_id, user_id, _) = args.expect("issue_id must be passed to insert a comment");
        ingest_stmt
            .ur_ingest_session_plm_comment_stmt
            .query_row(
                params![
                    issue_id,
                    &self.id,
                    &self.node_id,
                    &self.url,
                    &self.body,
                    &self.body_text,
                    &self.body_html,
                    user_id
                ],
                |row| row.get(0),
            )
            .map_err(|err| anyhow!("[insert plm comment: {}]", err.to_string()))
    }
}

impl InsertableResource for PlmIssueLabel {
    fn insert(
        &self,
        ingest_stmt: &mut IngestContext,
        args: Option<(String, String, String)>,
    ) -> Result<String> {
        let (project_id, issue_id, _) = args.expect("project_id must be passed to insert a label");
        ingest_stmt
            .ur_ingest_session_plm_acct_label_stmt
            .query_row(
                params![
                    project_id,
                    issue_id,
                    &self.name,
                    serde_json::to_string_pretty(&self)?
                ],
                |row| row.get(0),
            )
            .map_err(|err| anyhow!("[insert plm label: {}]", err.to_string()))
    }
}

impl InsertableResource for PlmIssueType {
    fn insert(
        &self,
        ingest_stmt: &mut IngestContext,
        _args: Option<(String, String, String)>,
    ) -> Result<String> {
        ingest_stmt
            .ur_ingest_session_plm_issue_type_stmt
            .query_row(
                params![
                    &self.avatar_id,
                    &self.description,
                    &self.icon_url,
                    &self.id,
                    &self.name,
                    &self.subtask,
                    &self.url
                ],
                |row| row.get(0),
            )
            .map_err(|err| anyhow!("[insert plm issue type: {}]", err.to_string()))
    }
}

impl InsertableResource for PlmIssueMilestone {
    fn insert(
        &self,
        ingest_stmt: &mut IngestContext,
        args: Option<(String, String, String)>,
    ) -> Result<String> {
        let (project_id, _, _) = args.expect("project_id must be passed to insert a milestone");
        ingest_stmt
            .ur_ingest_session_plm_milestone_stmt
            .query_row(
                params![
                    project_id,
                    &self.id,
                    &self.url,
                    &self.html_url,
                    &self.open_issues,
                    &self.closed_issues,
                    &self.due_on,
                    &self.closed_at,
                    serde_json::to_string_pretty(&self)?,
                    &self.created_at,
                ],
                |row| row.get(0),
            )
            .map_err(|err| anyhow!("[insert plm milestone: {}]", err.to_string()))
    }
}

impl InsertableResource for PlmIssue {
    fn insert(
        &self,
        ingest_stmt: &mut IngestContext,
        args: Option<(String, String, String)>,
    ) -> Result<String> {
        let (device_id, ingest_session_id, project_id) =
            args.expect("device_id must be passed to insert an issue");

        let uniform_resource_id: String = {
            ingest_stmt.ins_ur_stmt.query_row(
                params![
                    device_id,
                    ingest_session_id,
                    &None::<String>,
                    &self.url,
                    "json".to_string(),
                    &self.raw_issue,
                    {
                        let mut hasher = Sha1::new();
                        hasher.update(self.raw_issue.as_bytes());
                        format!("{:x}", hasher.finalize())
                    },
                    &self.raw_issue.as_bytes().len(),
                    &self.updated_at,
                    &None::<String>, // content_fm_body_attrs
                    &None::<String>, // frontmatter
                    &None::<String>,
                    project_id
                ],
                |row| row.get(0),
            )?
        };

        let assigned_to = self
            .assigned_to
            .clone()
            .map(|user| user.insert(ingest_stmt, None).unwrap());
        let user = self.user.insert(ingest_stmt, None)?;

        let issue_type_id = match &self.issue_type {
            None => None,
            Some(issue_type) => Some(issue_type.insert(ingest_stmt, None)?),
        };

        let issue_id: String = ingest_stmt
            .ur_ingest_session_plm_acct_project_issue_stmt
            .query_row(
                params![
                    ingest_session_id,
                    project_id,
                    uniform_resource_id,
                    &self.issue_id,
                    None::<String>,
                    &self.title,
                    &self.body,
                    &self.state,
                    assigned_to,
                    &self.url,
                    user,
                    &self.issue_number,
                    &self.closed_at,
                    &self.created_at,
                    &self.updated_at,
                    issue_type_id,
                    &self.time_estimate,
                    &self.aggregate_time_estimate,
                    &self.time_original_estimate,
                    &self.time_spent,
                    &self.aggregate_time_spent,
                    &self.aggregate_time_original_estimate,
                    &self.current_progress,
                    &self.workratio,
                    &self.total_progress,
                    &self.resolution_name,
                    &self.resolution_date,
                    &self.parent_issue_id
                ],
                |row| row.get(0),
            )
            .map_err(|err| anyhow!("[insert plm issue]: {}", err.to_string()))?;

        if let Some(milestone) = &self.milestone {
            milestone.insert(
                ingest_stmt,
                Some((project_id.clone(), "".to_string(), "".to_string())),
            )?;
        }

        for comment in &self.comments {
            comment.insert(
                ingest_stmt,
                Some((issue_id.clone(), user.clone(), "".to_string())),
            )?;
        }

        for label in &self.labels {
            label.insert(
                ingest_stmt,
                Some((project_id.clone(), issue_id.clone(), "".to_string())),
            )?;
        }

        for reaction in &self.reactions {
            let reaction_id = reaction.insert(ingest_stmt, None)?;
            let _: String = ingest_stmt
                .ur_ingest_session_plm_issue_reaction_stmt
                .query_row(params![issue_id, reaction_id, 1], |row| row.get(0))?;
        }

        Ok(issue_id)
    }
}
