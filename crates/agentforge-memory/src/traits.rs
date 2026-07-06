//! Memory trait definition.

use crate::{AgentMessage, RunId};
use async_trait::async_trait;

#[async_trait]
pub trait Memory: Send + Sync {
    async fn add_message(&self, run_id: RunId, message: AgentMessage) -> anyhow::Result<()>;

    async fn get_recent(&self, run_id: RunId, limit: usize) -> anyhow::Result<Vec<AgentMessage>>;

    async fn retrieve_relevant(&self, run_id: RunId, query: &str, k: usize) 
        -> anyhow::Result<Vec<AgentMessage>>;
}
