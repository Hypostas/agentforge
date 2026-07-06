//! Skill system foundation for AgentForge.
//!
//! Each of the 5 specialized agent systems owns its own set of high-quality,
//! versioned Skills. Skills represent reusable, structured procedures that
//! the system can execute reliably.
//!
//! This module defines the core abstractions. Self-improvement and automatic
//! skill extraction will be built on top of this foundation later.

pub mod context;
pub mod registry;
pub mod skill;
pub mod trajectory;

pub use context::SkillContext;
pub use registry::SkillRegistry;
pub use skill::{ProceduralSkill, SimpleSkill, Skill, SkillDefinition, SkillInput, SkillOutput, SkillParameter};
pub use trajectory::Trajectory;

/// Convenience function to create a simple executable skill from a definition + closure.
pub fn simple_skill<F>(definition: SkillDefinition, f: F) -> SimpleSkill<F>
where
    F: Fn(&mut SkillContext, serde_json::Value) -> anyhow::Result<serde_json::Value> + Send + Sync,
{
    SimpleSkill::new(definition, f)
}

/// Loads all `SKILL.md` files from a directory and returns their `SkillDefinition`s.
/// This is the basic disk loading foundation.
pub fn load_skills_from_dir(dir: impl AsRef<std::path::Path>) -> anyhow::Result<Vec<SkillDefinition>> {
    let dir = dir.as_ref();
    let mut skills = Vec::new();

    if !dir.exists() {
        return Ok(skills);
    }

    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();

        if path.is_file() && path.extension().and_then(|s| s.to_str()) == Some("md") {
            if let Ok(def) = SkillDefinition::from_file(&path) {
                skills.push(def);
            }
        }
    }

    Ok(skills)
}

// Re-export for convenience
pub use async_trait::async_trait;
