//! Model Provider abstraction layer for AgentForge.
//!
//! This module provides a declarative, extensible way to describe LLM providers
//! and how to obtain credentials for them.
//!
//! Inspired by battle-tested designs (e.g. Hermes), but adapted for AgentForge's
//! focus on reliability, strong contracts, and pluggable credential storage.

pub mod profile;
pub mod auth;
pub mod factory;
pub mod stores;

pub use profile::{ModelProviderProfile, AuthMethod, ProviderCapabilities};
pub use auth::{Credential, CredentialStore, ResolvedCredential};
pub use factory::resolve_llm_client;
pub use stores::EncryptedFileCredentialStore;
