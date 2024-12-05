use anyhow::{anyhow, Context};
use auth::Auth;
use reqwest::{header::HeaderMap, Client, Url};
use serde_json::{json, Value};
mod auth;
mod plm;

pub use plm::OpenProjectPLM;

#[derive(Debug, Clone)]
pub struct OpenProjectBuilder {
    host: String,
    token: Auth,
    protocol: &'static str,
}

impl OpenProjectBuilder {
    /// Create a new Open Project API client builder.
    pub fn new<H, T>(host: H, token: T) -> Self
    where
        H: Into<String>,
        T: Into<String>,
    {
        Self {
            protocol: "https",
            host: host.into(),
            token: Auth::Token(token.into()),
        }
    }

    pub async fn build(&self) -> anyhow::Result<OpenProjectClient> {
        OpenProjectClient::new(self.protocol, &self.host, self.token.clone()).await
    }
}

#[derive(Clone)]
pub struct OpenProjectClient {
    client: reqwest::Client,
    instance_url: Url,
    rest_url: Url,
    auth: Auth,
}

impl std::fmt::Debug for OpenProjectClient {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("OpenProjectClient")
            .field("instance_url", &self.instance_url)
            .field("rest_url", &self.rest_url)
            .finish()
    }
}

impl OpenProjectClient {
    async fn new(protocol: &str, host: &str, auth: Auth) -> anyhow::Result<Self> {
        let instance_url = Url::parse(&format!("{}://{}/", protocol, host))?;
        let rest_url = Url::parse(&format!("{}://{}/api/v3/", protocol, host))?;

        let client = Client::new();

        let api = OpenProjectClient {
            client,
            instance_url,
            rest_url,
            auth,
        };

        api.auth
            .check_connection(&api)
            .await
            .with_context(|| "[open project]: initializing OpenProjectClient")?;

        Ok(api)
    }

    fn construct_filter(&self, project: &str) -> String {
        json!([{"name_and_identifier": { "operator": "=", "values": [project] }}]).to_string()
    }

    async fn project_details(&self, project: &str) -> anyhow::Result<Value> {
        let url = format!(
            "{}/projects?filters={}",
            self.rest_url,
            self.construct_filter(project)
        );
        let res = self
            .get_request(url, "[OpenProjectClient]: project_details")
            .await?;

        if let Some(elements) = res["_embedded"]["elements"].as_array() {
            if elements.len() > 1 {
                return Err(anyhow!("Found more than one project with name: {project}"));
            }

            let project = elements
                .first()
                .ok_or_else(|| anyhow!("Failed to get project from elements"))?;
            Ok(project.clone())
        } else {
            Err(anyhow!(
                "Failed to fetch project details. Please check the query"
            ))
        }
    }

    async fn get_user(&self, user_id: &str) -> anyhow::Result<Value> {
        let url = format!("{}/users/{}", self.rest_url, user_id);
        self.get_request(url, "[OpenProjectClient]: getting single user request")
            .await
    }

    async fn get_status(&self, status_id: &str) -> anyhow::Result<Value> {
        let url = format!("{}/statuses/{}", self.rest_url, status_id);
        self.get_request(url, "[OpenProjectClient]: getting status request")
            .await
    }

    async fn get_work_package(&self, work_package_id: &str) -> anyhow::Result<Value> {
        let url = format!("{}/work_packages/{}", self.rest_url, work_package_id);
        self.get_request(url, "[OpenProjectClient]: single work_package request")
            .await
    }

    async fn get_work_package_type(&self, type_id: &str) -> anyhow::Result<Value> {
        let url = format!("{}/types/{}", self.rest_url, type_id);
        self.get_request(url, "[OpenProjectClient]: single work_package request")
            .await
    }

    async fn get_work_package_version(&self, version_id: &str) -> anyhow::Result<Value> {
        let url = format!("{}/versions/{}", self.rest_url, version_id);
        self.get_request(url, "[OpenProjectClient]: version request")
            .await
    }

    async fn work_packages(&self, project_id: &str, batch_size: u64) -> anyhow::Result<Vec<Value>> {
        let url = format!(
            "{}/projects/{}/work_packages?pageSize={}",
            self.rest_url, project_id, batch_size
        );
        let response = self
            .get_request(url, "[OpenProjectClient]: work_packages request")
            .await?;

        response["_embedded"]["elements"]
            .as_array()
            .cloned()
            .ok_or_else(|| anyhow!("Failed to fetch work packages. Please check the query"))
    }

    async fn work_package_relations(&self, work_package_id: &str) -> anyhow::Result<Vec<Value>> {
        let url = format!(
            "{}/work_packages/{}/relations",
            self.rest_url, work_package_id
        );
        let response = self
            .get_request(url, "[OpenProjectClient]: work_package relations request")
            .await?;

            response["_embedded"]["elements"]
            .as_array()
            .cloned()
            .ok_or_else(|| {
                anyhow!("Failed to fetch work package relations. Please check the query")
            })
    }

    /// For open project, a comment is also an activity and it is the same API for both.
    /// The only difference is that a comment has _type: Activity::Comment and comment field is not null.
    async fn work_package_activities(&self, work_package_id: &str) -> anyhow::Result<Vec<Value>> {
        let url = format!(
            "{}/work_packages/{}/activities",
            self.rest_url, work_package_id
        );
        let response = self
            .get_request(url, "[OpenProjectClient]: work_package activities request")
            .await?;

        response["_embedded"]["elements"]
            .as_array()
            .cloned()
            .ok_or_else(|| {
                anyhow!("Failed to fetch work package activities. Please check the query")
            })
    }

    async fn get_request(&self, url: String, context: &'static str) -> anyhow::Result<Value> {
        let mut headers = HeaderMap::new();
        self.auth.set_header(&mut headers)?;

        let response = self
            .client
            .get(&url)
            .headers(headers)
            .send()
            .await
            .with_context(|| context)?;

        response.json().await.map_err(anyhow::Error::from)
    }
}
