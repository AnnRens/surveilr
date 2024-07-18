use anyhow::Context;
use auth::Auth;
use reqwest::{Client, Url};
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
}
