use anyhow::anyhow;
/// # Overview:
///
/// [Microsoft Client Credentials](https://docs.microsoft.com/en-us/azure/active-directory/develop/v2-oauth2-client-creds-grant-flow)
///
/// OAuth 2.0 client credentials grant for server-to-server authentication.
/// This is a truly non-interactive flow that requires:
/// 1. Application registered in Azure AD with application permissions (not delegated)
/// 2. Admin consent granted once for the application
/// 3. Client ID, Client Secret, and Tenant ID
///
/// Once configured, the application can obtain access tokens programmatically
/// without any user interaction, making it suitable for automated/daemon scenarios.
use graph_rs_sdk::oauth::AccessToken;
use serde::{Deserialize, Serialize};
use tracing::info;

use crate::Microsoft365Config;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct TokenResponse {
    access_token: String,
    token_type: String,
    expires_in: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    refresh_token: Option<String>,
}

/// Request an access token using client credentials flow (non-interactive)
pub async fn get_access_token(config: &Microsoft365Config) -> anyhow::Result<AccessToken> {
    let tenant_id = config
        .tenant_id
        .as_ref()
        .ok_or_else(|| anyhow!("Tenant ID is required for client credentials flow"))?;

    let token_url = format!(
        "https://login.microsoftonline.com/{}/oauth2/v2.0/token",
        tenant_id
    );

    info!("Requesting access token using client credentials flow");

    let client = reqwest::Client::new();
    let params = [
        ("client_id", config.client_id.as_str()),
        ("client_secret", config.client_secret.as_str()),
        ("scope", "https://graph.microsoft.com/.default"),
        ("grant_type", "client_credentials"),
    ];

    let response = client
        .post(&token_url)
        .form(&params)
        .send()
        .await
        .map_err(|e| anyhow!("Failed to send token request: {}", e))?;

    if response.status().is_success() {
        let token_response: TokenResponse = response
            .json()
            .await
            .map_err(|e| anyhow!("Failed to parse token response: {}", e))?;

        info!("Successfully obtained access token");

        // Convert to AccessToken type used by graph_rs_sdk
        // AccessToken::new signature: (token_type, expires_in, scope, access_token)
        let access_token = AccessToken::new(
            &token_response.token_type,
            token_response.expires_in,
            "https://graph.microsoft.com/.default",
            &token_response.access_token,
        );

        Ok(access_token)
    } else {
        let status = response.status();
        let error_body: serde_json::Value = response
            .json()
            .await
            .unwrap_or_else(|_| serde_json::json!({"error": "unknown"}));

        if let Some(err) = error_body["error_description"].as_str() {
            eprintln!("Failed to authenticate: {}", err);
        }

        Err(anyhow!(
            "Token request failed with status {}: {}",
            status,
            error_body
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_config() -> Microsoft365Config {
        Microsoft365Config {
            client_id: "test_client_id".to_string(),
            client_secret: "test_client_secret".to_string(),
            tenant_id: Some("test_tenant".to_string()),
            redirect_uri: None,
            mode: crate::TokenGenerationMethod::ClientCredential,
            auth_server: None,
            mailbox: None,
        }
    }

    #[tokio::test]
    async fn test_get_access_token_without_tenant() {
        let mut config = create_test_config();
        config.tenant_id = None;

        let result = get_access_token(&config).await;

        assert!(result.is_err());
        assert_eq!(
            result.unwrap_err().to_string(),
            "Tenant ID is required for client credentials flow"
        );
    }

    #[tokio::test]
    async fn test_get_access_token_with_invalid_credentials() {
        let config = create_test_config();
        let result = get_access_token(&config).await;

        // This will fail because we're using test credentials
        assert!(result.is_err());
    }
}
