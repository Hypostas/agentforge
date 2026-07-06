use std::collections::HashMap;
use std::sync::Arc;

use super::{Skill, SkillDefinition};

/// A registry of Skills owned by one specific agent system.
///
/// Each of the five core agent systems (Research, Coding, Investigation,
/// Long-Running Operator, Multi-Step Workflow) maintains its own `SkillRegistry`.
/// This enforces the design where skills are primarily owned and evolved by
/// the specialized system they belong to.
pub struct SkillRegistry {
    /// Keyed by "name@version"
    skills: HashMap<String, Arc<dyn Skill>>,
}

impl SkillRegistry {
    pub fn new() -> Self {
        Self {
            skills: HashMap::new(),
        }
    }

    /// Register a new skill. If a skill with the exact same name+version already
    /// exists, it will be replaced (last one wins).
    pub fn register(&mut self, skill: Arc<dyn Skill>) {
        let def = skill.definition();
        let key = format!("{}@{}", def.name, def.version);
        self.skills.insert(key, skill);
    }

    /// Get a skill by name. Returns the highest version available.
    /// For now this is a simple string comparison — proper semver sorting
    /// can be added later.
    pub fn get(&self, name: &str) -> Option<Arc<dyn Skill>> {
        self.skills
            .iter()
            .filter(|(k, _)| k.starts_with(&format!("{}@", name)))
            .max_by(|(a, _), (b, _)| a.cmp(b))
            .map(|(_, s)| Arc::clone(s))
    }

    /// Get a specific version of a skill.
    pub fn get_version(&self, name: &str, version: &str) -> Option<Arc<dyn Skill>> {
        let key = format!("{}@{}", name, version);
        self.skills.get(&key).cloned()
    }

    /// List all skills (returns their definitions for inspection).
    pub fn list(&self) -> Vec<SkillDefinition> {
        self.skills.values().map(|s| s.definition().clone()).collect()
    }

    /// Number of skills currently registered.
    pub fn len(&self) -> usize {
        self.skills.len()
    }

    pub fn is_empty(&self) -> bool {
        self.skills.is_empty()
    }
}

impl Default for SkillRegistry {
    fn default() -> Self {
        Self::new()
    }
}
