use anyhow::{anyhow, Context, Result};
use resource_plm::{
    elaboration::PlmElaboration, PlmAuthor, PlmComment, PlmIssue, PlmIssueLabel, PlmIssueMilestone,
    PlmIssueType, PlmReaction, Project,
};
use rusqlite::params;
use sha1::{Digest, Sha1};

use crate::ingest::{
    shared::{InsertableResource, ResourceElaboration},
    IngestContext,
};

impl InsertableResource<PlmElaboration> for Project {
    fn insert(
        &self,
        ingest_stmt: &mut IngestContext,
        args: Option<(String, String, String)>,
        elaboration: &mut ResourceElaboration<PlmElaboration>,
    ) -> Result<String> {
        let (acct_id, _, _) = args.expect("acct_id must be passed to insert a project");

        ingest_stmt
            .ur_ingest_session_plm_acct_project_stmt
            .query_row(
                params![
                    &elaboration.ingest_session_id,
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

impl InsertableResource<PlmElaboration> for PlmReaction {
    fn insert(
        &self,
        ingest_stmt: &mut IngestContext,
        _args: Option<(String, String, String)>,
        _elaboration: &mut ResourceElaboration<PlmElaboration>,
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

impl InsertableResource<PlmElaboration> for PlmAuthor {
    fn insert(
        &self,
        ingest_stmt: &mut IngestContext,
        _args: Option<(String, String, String)>,
        _elaboration: &mut ResourceElaboration<PlmElaboration>,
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

impl InsertableResource<PlmElaboration> for PlmComment {
    fn insert(
        &self,
        ingest_stmt: &mut IngestContext,
        args: Option<(String, String, String)>,
        _elaboration: &mut ResourceElaboration<PlmElaboration>,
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

impl InsertableResource<PlmElaboration> for PlmIssueLabel {
    fn insert(
        &self,
        ingest_stmt: &mut IngestContext,
        args: Option<(String, String, String)>,
        _elaboration: &mut ResourceElaboration<PlmElaboration>,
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

impl InsertableResource<PlmElaboration> for PlmIssueType {
    fn insert(
        &self,
        ingest_stmt: &mut IngestContext,
        _args: Option<(String, String, String)>,
        _elaboration: &mut ResourceElaboration<PlmElaboration>,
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

impl InsertableResource<PlmElaboration> for PlmIssueMilestone {
    fn insert(
        &self,
        ingest_stmt: &mut IngestContext,
        args: Option<(String, String, String)>,
        _elaboration: &mut ResourceElaboration<PlmElaboration>,
    ) -> Result<String> {
        let (project_id, _, _) = args.expect("project_id must be passed to insert a milestone");
        ingest_stmt
            .ur_ingest_session_plm_milestone_stmt
            .query_row(
                params![
                    project_id,
                    &self.title,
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

impl InsertableResource<PlmElaboration> for PlmIssue {
    fn insert(
        &self,
        ingest_stmt: &mut IngestContext,
        args: Option<(String, String, String)>,
        elaboration: &mut ResourceElaboration<PlmElaboration>,
    ) -> Result<String> {
        let (project_id, _, _) = args.expect("project_id must be passed to insert an issue");

        let uniform_resource_id: String = {
            ingest_stmt.ins_ur_stmt.query_row(
                params![
                    elaboration.device_id,
                    elaboration.ingest_session_id,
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
            .map(|user| user.insert(ingest_stmt, None, elaboration).unwrap());
        let user = self.user.insert(ingest_stmt, None, elaboration)?;

        let issue_type_id = match &self.issue_type {
            None => None,
            Some(issue_type) => Some(issue_type.insert(ingest_stmt, None, elaboration)?),
        };

        let issue_id: String = ingest_stmt
            .ur_ingest_session_plm_acct_project_issue_stmt
            .query_row(
                params![
                    elaboration.ingest_session_id,
                    project_id,
                    uniform_resource_id,
                    &self.issue_id,
                    &self.parent_issue_id,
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
                    &self.parent_issue_id,
                    &self.elaboration
                ],
                |row| row.get(0),
            )
            .map_err(|err| anyhow!("[insert plm issue]: {}", err.to_string()))?;

            {
                ingest_stmt
                    .ur_graph_edge_ins_stmt
                    .execute(params![
                        "plm",
                        "ingest_plm_issue",
                        issue_id,
                        uniform_resource_id,
                        None::<&String>
                    ])
                    .with_context(|| "[ingest_plm]: create an edge for imap message")?;
            }

        if let Some(milestone) = &self.milestone {
            milestone.insert(
                ingest_stmt,
                Some((project_id.clone(), "".to_string(), "".to_string())),
                elaboration,
            )?;
        }

        for comment in &self.comments {
            comment.insert(
                ingest_stmt,
                Some((issue_id.clone(), user.clone(), "".to_string())),
                elaboration,
            )?;
        }

        for label in &self.labels {
            label.insert(
                ingest_stmt,
                Some((project_id.clone(), issue_id.clone(), "".to_string())),
                elaboration,
            )?;
        }

        for reaction in &self.reactions {
            let reaction_id = reaction.insert(ingest_stmt, None, elaboration)?;
            let _: String = ingest_stmt
                .ur_ingest_session_plm_issue_reaction_stmt
                .query_row(params![issue_id, reaction_id, 1], |row| row.get(0))?;
        }

        for attachment in &self.attachments {
            attachment.insert(
                ingest_stmt,
                Some((project_id.clone(), "".to_string(), "".to_string())),
                elaboration,
            )?;
        }

        Ok(issue_id)
    }
}
