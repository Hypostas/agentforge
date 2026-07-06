//! Memory abstractions and implementations for AgentForge.

pub use agentforge_types::{AgentMessage, RunId};

mod in_memory;
pub use in_memory::InMemoryMemory;

mod traits;
pub use traits::Memory;
