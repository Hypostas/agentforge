//! In-memory memory implementation.

use crate::{AgentMessage, Memory, RunId};
use async_trait::async_trait;
use std::collections::HashMap;
use std::sync::Mutex;

pub struct InMemoryMemory {
    store: Mutex<HashMap<RunId, Vec<AgentMessage>>>,
}

impl Default for InMemoryMemory {
    fn default() -> Self {
        Self {
            store: Mutex::new(HashMap::new()),
        }
    }
}

#[async_trait]
impl Memory for InMemoryMemory {
    async fn add_message(&self, run_id: RunId, message: AgentMessage) -> anyhow::Result<()> {
        let mut store = self.store.lock().unwrap();
        store.entry(run_id).or_default().push(message);
        Ok(())
    }

    async fn get_recent(&self, run_id: RunId, limit: usize) -> anyhow::Result<Vec<AgentMessage>> {
        let store = self.store.lock().unwrap();
        let messages = store.get(&run_id).cloned().unwrap_or_default();
        let start = messages.len().saturating_sub(limit);
        Ok(messages[start..].to_vec())
    }

    async fn retrieve_relevant(&self, run_id: RunId, _query: &str, k: usize) 
        -> anyhow::Result<Vec<AgentMessage>> {
        let store = self.store.lock().unwrap();
        let messages = store.get(&run_id).cloned().unwrap_or_default();
        Ok(messages.into_iter().rev().take(k).collect())
    }
}
