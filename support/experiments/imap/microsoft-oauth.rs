#!/usr/bin/env rust-script
//! This is a regular crate doc comment, but it also contains a partial
//! Cargo manifest.  Note the use of a *fenced* code block, and the
//! `cargo` "language".
//!
//! ```cargo
//! [dependencies]
//! graph-rs-sdk = "2.0.0"
//! tokio = { version = "1.38.0", features = ["full"] }
//! ```
//! 

use graph_rs_sdk::identity::{
    AuthorizationCodeCredential, ConfidentialClientApplication, Token, TokenCredentialExecutor,
};

#[tokio::main]
async fn main() {
    let mut confidential_client = ConfidentialClientApplication::builder("4961b791-3590-470a-94d2-77079a4faa95")
    .with_client_secret("VU68Q~Nu5aFAyH7A1hW2PWlhfovXWAG65n2t5cgk")
    .with_tenant("44e4798f-fb1e-4bc2-a3db-71caf052b4d4")
    .build();

let response = confidential_client.execute_async().await.unwrap();
println!("{response:#?}");

let token: Token = response.json().await.unwrap();
println!("{:#?}", token.access_token);
}