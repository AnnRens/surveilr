use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Serialize, Deserialize)]
/// Elaboration on the events and happenings while fetching emails from the server and ingesting
pub struct PlmElaboration {
    /// The configuration, which include the CLI arguments
    pub config: Value,
}
