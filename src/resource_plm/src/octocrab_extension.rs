use async_trait::async_trait;
use octocrab::{models, Page};

#[async_trait]
/// This traits adds extensible capabilties to octocrab to enable us
/// to rections for now, until, I or some other 
/// adds the feature upstream.
trait ReactionExtension {
    /// Get all reactions on a resource. Either on an issue or a release or a comment
    async fn list_reactions(&self, url: &str) -> anyhow::Result<Page<models::reactions::Reaction>>;
}