use anyhow::{anyhow, Context};
use auth::Auth;
use reqwest::{header::HeaderMap, Client, Url};
mod auth;
mod plm;

pub use plm::OpenProjectPLM;
use serde_json::{json, Value};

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
    /// The client to use for API calls.
    client: reqwest::Client,
    /// The base URL to use for API calls.
    instance_url: Url,
    /// The authentication information to use when communicating with Gitlab.
    auth: Auth,
    /// The base URL to use for REST API calls.
    rest_url: Url,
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
        let filter = json!([
            {"name_and_identifier": { "operator": "=", "values": [project] }}
        ]);
        filter.to_string()
    }

    async fn project_details(&self, project: &str) -> anyhow::Result<serde_json::Value> {
        let base_url = self.rest_url.clone();
        let url = format!(
            "{base_url}projects?filters={}",
            self.construct_filter(project)
        );
        let mut headers = HeaderMap::new();
        self.auth.set_header(&mut headers)?;
        let client = self.client.clone();

        let res = client
            .get(url)
            .headers(headers)
            .send()
            .await
            .with_context(|| "[OpenProjectClient]: project_details")?;

        let raw_res: serde_json::Value = res.json().await?;
        if let Some(elements) = raw_res["_embedded"]["elements"].as_array() {
            // println!("{elements:#?}");
            if elements.len() > 1 {
                return Err(anyhow!("Found more than one project with name: {project}"));
            }

            let project = elements
                .first()
                .ok_or_else(|| anyhow!("Failed to get project from elements"))?;
            // println!("{project}");
            Ok(project.clone())
        } else {
            Err(anyhow!(
                "Failed to fetch project details. Please check the query"
            ))
        }
    }

    async fn get_user(&self, user_id: &str) -> anyhow::Result<Value> {
        let base_url = self.rest_url.clone();
        let url = format!("{base_url}users/{user_id}");

        let mut headers = HeaderMap::new();
        self.auth.set_header(&mut headers)?;
        let client = self.client.clone();

        let res = client
            .get(url)
            .headers(headers)
            .send()
            .await
            .with_context(|| "[OpenProjectClient]: getting single user request")?;

        Ok(res.json().await?)
    }

    async fn get_status(&self, status_id: &str) -> anyhow::Result<Value> {
        let base_url = self.rest_url.clone();
        let url = format!("{base_url}statuses/{status_id}");

        let mut headers = HeaderMap::new();
        self.auth.set_header(&mut headers)?;
        let client = self.client.clone();

        let res = client
            .get(url)
            .headers(headers)
            .send()
            .await
            .with_context(|| "[OpenProjectClient]: getting status request")?;

        Ok(res.json().await?)
    }

    async fn get_work_package(&self, work_package_id: &str) -> anyhow::Result<Value> {
        let base_url = self.rest_url.clone();
        let url = format!("{base_url}work_packages/{work_package_id}");

        let mut headers = HeaderMap::new();
        self.auth.set_header(&mut headers)?;
        let client = self.client.clone();

        let res = client
            .get(url)
            .headers(headers)
            .send()
            .await
            .with_context(|| "[OpenProjectClient]: single work_package request")?;

        Ok(res.json().await?)
    }

    async fn get_work_package_type(&self, type_id: &str) -> anyhow::Result<Value> {
        let base_url = self.rest_url.clone();
        let url = format!("{base_url}types/{type_id}");

        let mut headers = HeaderMap::new();
        self.auth.set_header(&mut headers)?;
        let client = self.client.clone();

        let res = client
            .get(url)
            .headers(headers)
            .send()
            .await
            .with_context(|| "[OpenProjectClient]: single work_package request")?;

        Ok(res.json().await?)
    }

    async fn work_packages(&self, project_id: &str, batch_size: u64) -> anyhow::Result<Vec<Value>> {
        let base_url = self.rest_url.clone();
        let url = format!("{base_url}projects/{project_id}/work_packages?pageSize={batch_size}");
        let mut headers = HeaderMap::new();
        self.auth.set_header(&mut headers)?;
        let client = self.client.clone();

        let res = client
            .get(url)
            .headers(headers)
            .send()
            .await
            .with_context(|| "[OpenProjectClient]: work_packages request")?;

        let raw_res: serde_json::Value = res.json().await?;
        let _total = &raw_res["total"];

        if let Some(elements) = raw_res["_embedded"]["elements"].as_array() {
            Ok(elements.clone())
        } else {
            Err(anyhow!(
                "Failed to fetch  work packages. Please check the query"
            ))
        }
    }
}
