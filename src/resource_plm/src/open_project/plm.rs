use super::OpenProjectClient;
use crate::{
    open_project::OpenProjectBuilder, PlmAuthor, PlmComment, PlmIssue, PlmIssueType, Project, PLM,
};
use anyhow::{anyhow, Context};
use async_recursion::async_recursion;
use async_trait::async_trait;
use indicatif::ProgressBar;
use serde_json::{json, Value};

#[derive(Debug, Clone)]
pub struct OpenProjectPLM {
    pub client: Option<OpenProjectClient>,
    pub host: String,
    pub token: String,
    pub project: String,
    pub batch_size: u64,
    pub progress: Option<ProgressBar>,
}

impl OpenProjectPLM {
    async fn get_user(&self, href: &str) -> anyhow::Result<PlmAuthor> {
        let user_id = self.extract_id_from_href(href, "User link")?;
        let client = self.get_client()?;
        let user = client.get_user(&user_id).await.with_context(|| {
            format!(
                "[open_project_plm]: Failed to get user: {} for project: {}",
                href, self.project
            )
        })?;
        PlmAuthor::try_from_open_project(user)
    }

    async fn get_status(&self, href: &str) -> anyhow::Result<String> {
        println!("Fetching the status of the work package...");
        let status_id = self.extract_id_from_href(href, "Status link")?;
        let client = self.get_client()?;
        let status = client.get_status(&status_id).await.with_context(|| {
            format!(
                "[open_project_plm]: Failed to get status: {} for project: {}",
                href, self.project
            )
        })?;
        Ok(status["name"].as_str().unwrap_or_default().to_string())
    }

    async fn get_work_package_type(&self, href: &str) -> anyhow::Result<PlmIssueType> {
        println!("Fetching the type of the work package...");
        let type_id = self.extract_id_from_href(href, "Type link")?;
        let client = self.get_client()?;
        let work_package_type =
            client
                .get_work_package_type(&type_id)
                .await
                .with_context(|| {
                    format!(
                        "[open_project_plm]: Failed to get work package type: {} for project: {}",
                        href, self.project
                    )
                })?;
        PlmIssueType::try_from_open_project(work_package_type)
    }

    async fn get_work_package_version(&self, href: &str) -> anyhow::Result<Value> {
        println!("Fetching the version of the work package...");
        let version_id = self.extract_id_from_href(href, "version link")?;
        let client = self.get_client()?;
        client
            .get_work_package_version(&version_id)
            .await
            .with_context(|| {
                format!(
                    "[open_project_plm]: Failed to get work package version: {} for project: {}",
                    href, self.project
                )
            })
    }

    async fn get_work_package_relations(
        &self,
        href: &str,
    ) -> anyhow::Result<Vec<Value>> {
        println!("Fetching the relation of the work package...");
        let  work_package_id = self.extract_id_from_href(href, "relations link")?;

        let client = self.get_client()?;
        client
            .work_package_relations(&work_package_id)
            .await
            .with_context(|| {
                format!(
                    "[open_project_plm]: Failed to get work package relations: {} for project: {}",
                    work_package_id, self.project
                )
            })
    }

    async fn get_work_package_activities_and_comments(
        &self,
        href: &str,
    ) -> anyhow::Result<Vec<PlmComment>> {
        println!("Fetching the activities of the work package...");
        let activity_id = self.extract_id_from_href(href, "Activities link")?;
        let client = self.get_client()?;

        let activities = client
            .work_package_activities(&activity_id)
            .await
            .with_context(|| {
                format!(
                    "[open_project_plm]: Failed to get work package activities: {} for project: {}",
                    href, self.project
                )
            })?;

        let mut comments = Vec::new();

        for activity in activities {
            if let Some(activity_type) = activity["_type"].as_str() {
                let user = {
                    if let Some(href) = activity["_links"]["user"]["href"].as_str() {
                        let user = self
                            .get_user(href)
                            .await
                            .with_context(|| "Failed to get user that made comment")?;
                        Some(user)
                    } else {
                        None
                    }
                };

                match activity_type {
                    "Activity::Comment" => {
                        let mut comment = PlmComment::try_from_open_project(activity)?;
                        comment.user = user.unwrap_or_default();
                        comments.push(comment);
                    }
                    "Activity" => {}
                    _ => {}
                }
            }
        }

        Ok(comments)
    }

    async fn get_single_work_package(
        &self,
        href: &str,
        parent_issue_id: &str,
        issues: &mut Vec<PlmIssue>,
    ) -> anyhow::Result<PlmIssue> {
        let work_package_id = self.extract_id_from_href(href, "Work package link")?;
        let client = self.get_client()?;
        let work_package = client
            .get_work_package(&work_package_id)
            .await
            .with_context(|| {
                format!(
                    "[open_project_plm]: Failed to get children work packages: {} for project: {}",
                    href, self.project
                )
            })?;
        let mut issue = PlmIssue::try_from_open_project(work_package.clone())?;
        issue.parent_issue_id = Some(parent_issue_id.to_string());
        self.get_work_package_details(&work_package, &mut issue, issues)
            .await?;
        Ok(issue)
    }

    #[async_recursion]
    async fn get_work_package_details(
        &self,
        raw_work_package: &Value,
        issue: &mut PlmIssue,
        issues: &mut Vec<PlmIssue>,
    ) -> anyhow::Result<()> {
        let links = &raw_work_package["_links"];

        issue.state = self
            .get_status(links["status"]["href"].as_str().unwrap_or_default())
            .await?;

        if let Some(assignee_href) = links["assignee"]["href"].as_str() {
            issue.assigned_to = Some(self.get_user(assignee_href).await?);
        }

        issue.user = self
            .get_user(links["author"]["href"].as_str().unwrap_or_default())
            .await?;

        issue.issue_type = Some(
            self.get_work_package_type(links["type"]["href"].as_str().unwrap_or_default())
                .await?,
        );

        if let Some(href) = links["activities"]["href"].as_str() {
            issue.comments_url = Some(href.to_string());
            issue.comments = self.get_work_package_activities_and_comments(href).await?;
        }

        if let Some(version_href) = links["version"]["href"].as_str() {
            let versions = self.get_work_package_version(version_href).await?;
            issue.elaboration["version"] = json!(versions);
        }

        if let Some(relation_href) = links["relations"]["href"].as_str() {
            let relations = self.get_work_package_relations(relation_href).await?;
            issue.elaboration["relations"] = json!(relations);
        }

        issues.push(issue.clone());

        self.process_child_work_packages(links["children"].as_array(), &issue.issue_id, issues)
            .await?;
        Ok(())
    }

    #[async_recursion]
    async fn process_child_work_packages(
        &self,
        children: Option<&Vec<Value>>,
        parent_issue_id: &str,
        issues: &mut Vec<PlmIssue>,
    ) -> anyhow::Result<()> {
        if let Some(children) = children {
            for child in children {
                if let Some(href) = child["href"].as_str() {
                    let child_issue = self
                        .get_single_work_package(href, parent_issue_id, issues)
                        .await
                        .with_context(|| "[open_project_plm]: Failed to get child work package")?;
                    issues.push(child_issue);
                }
            }
        }
        Ok(())
    }

    fn extract_id_from_href(&self, href: &str, error_message: &str) -> anyhow::Result<String> {
        let parts: Vec<&str> = href.split('/').collect();
        if parts.len() > 3 {
            Ok(parts[4].to_string())
        } else {
            Err(anyhow!("{} is incorrect: {}", error_message, href))
        }
    }

    fn get_client(&self) -> anyhow::Result<OpenProjectClient> {
        self.client
            .clone()
            .ok_or_else(|| anyhow!("OpenProject client is not initialized"))
    }
}

#[async_trait]
impl PLM for OpenProjectPLM {
    fn product_name(&self) -> String {
        "Open Project".to_string()
    }

    fn org_name(&self) -> String {
        format!("{}/{}", self.host, self.project)
    }

    fn progress(&mut self) -> bool {
        self.progress.is_some()
    }

    async fn init(&mut self) -> anyhow::Result<()> {
        let builder = OpenProjectBuilder::new(&self.host, &self.token);
        let client = builder
            .build()
            .await
            .with_context(|| "[open_project_plm]: Failed to initialize client")?;
        self.client = Some(client);
        Ok(())
    }

    async fn project_details(&mut self) -> anyhow::Result<Project> {
        let client = self.get_client()?;
        let response = client
            .project_details(&self.project)
            .await
            .with_context(|| {
                format!(
                    "[open_project_plm]: Failed to get project details for {}",
                    self.project
                )
            })?;
        Project::try_from_open_project(response).with_context(|| {
            "[open_project_plm]: Failed to convert raw response to intended Project structure"
        })
    }

    async fn process_issues_in_project(&mut self, project: &mut Project) -> anyhow::Result<()> {
        println!("Processing work packacges for project: {}...", project.name);
        let client = self.get_client()?;
        let project_id = project.id.clone().unwrap();
        let work_packages = client
            .work_packages(&project_id, self.batch_size)
            .await
            .with_context(|| {
                format!(
                    "[open_project_plm]: Failed to get work packages for project: {}",
                    self.project
                )
            })?;
        let mut issues = Vec::new();
        for work_package in work_packages {
            let mut issue = PlmIssue::try_from_open_project(work_package.clone())?;
            self.get_work_package_details(&work_package, &mut issue, &mut issues)
                .await?;
        }
        project.issues = issues;
        Ok(())
    }
}
