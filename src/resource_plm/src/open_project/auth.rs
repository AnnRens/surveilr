use anyhow::{anyhow, Context};
use base64::Engine;
use reqwest::header::{self, HeaderMap, HeaderValue};

use super::OpenProjectClient;

/// An Opeen Project token
///
#[derive(Debug, Clone)]
pub enum Auth {
    /// A personal access token, obtained through Open Project user settings
    Token(String),
    // An OAuth2 token, obtained through the OAuth2 flow
    // OAuth2(String),
}

impl Auth {
    pub fn set_header<'a>(
        &self,
        headers: &'a mut HeaderMap<HeaderValue>,
    ) -> anyhow::Result<&'a mut HeaderMap<HeaderValue>> {
        match self {
            Auth::Token(token) => {
                let token = format!("apikey:{token}");
                let encoded_token = format!(
                    "Basic {}",
                    base64::engine::general_purpose::STANDARD_NO_PAD.encode(token)
                );
                println!("{encoded_token}");

                let mut token_header_value = HeaderValue::from_str(&encoded_token)?;
                token_header_value.set_sensitive(true);
                headers.insert(header::AUTHORIZATION, token_header_value);
            } // Auth::OAuth2(token) => {
              //     let value = format!("Bearer {}", token);
              //     let mut token_header_value = HeaderValue::from_str(&value)?;
              //     token_header_value.set_sensitive(true);
              //     headers.insert(header::AUTHORIZATION, token_header_value);
              // }
        }

        Ok(headers)
    }

    pub async fn check_connection(&self, client: &OpenProjectClient) -> anyhow::Result<()> {
        let base_url = client.rest_url.clone();
        let url = format!("{base_url}users/me");
        let mut headers = HeaderMap::new();
        self.set_header(&mut headers)?;
        let client = client.client.clone();

        let res = client
            .get(url)
            .headers(headers)
            .send()
            .await
            .with_context(|| "[open project]: check_connection")?;

        let user_data: serde_json::Value = res.json().await?;
        // the API returns {name: "Anonymous"} for unauthenticated requests to /me
        match user_data["name"].as_str() {
            Some(name) => {
                if name == "Anonymous" {
                    return Err(anyhow!("Failed to authenticate user. Invalid credential"));
                } else {
                    {}
                }
            }
            None => return Err(anyhow!("Failed to authenticate user. Invalid credential")),
        };

        Ok(())
    }
}
