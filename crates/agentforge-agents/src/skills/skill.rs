use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// A complete declarative definition of a Skill.
///
/// This is the canonical representation of a skill — whether it was defined
/// in Rust code or loaded from a `SKILL.md` file.
///
/// `SkillDefinition` is **data**, while `Skill` (the trait) is the **executable** version.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillDefinition {
    /// Unique identifier for this skill within its owning system.
    pub name: String,

    /// Human-readable description of what the skill does.
    pub description: String,

    /// Semantic version (e.g. "1.3.0").
    pub version: String,

    /// Which of the 5 core agent systems owns this skill.
    /// Examples: "research", "coding", "investigation", "long_running", "workflow"
    pub owner_system: String,

    /// Input parameters this skill expects.
    pub inputs: Vec<SkillParameter>,

    /// Outputs this skill is expected to produce on success.
    pub outputs: Vec<SkillParameter>,

    /// What constitutes successful completion of this skill.
    /// These are used for evaluation, self-improvement, and verification.
    #[serde(default)]
    pub success_criteria: Vec<String>,

    /// Tags for discovery, categorization, and conditional activation.
    #[serde(default)]
    pub tags: Vec<String>,

    /// Optional free-form metadata.
    #[serde(default)]
    pub metadata: HashMap<String, String>,

    /// Optional structured instructions (especially useful when loaded from markdown).
    /// This can contain the actual procedure, reasoning guidelines, examples, etc.
    #[serde(default)]
    pub instructions: Option<String>,

    /// Dependencies on other skills (by name, within the same owner system).
    #[serde(default)]
    pub depends_on: Vec<String>,

    /// Dependencies on specific tools (by tool name).
    #[serde(default)]
    pub requires_tools: Vec<String>,
}

/// Represents a single input or output parameter for a skill.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillParameter {
    pub name: String,
    pub description: String,
    pub required: bool,

    /// JSON Schema for the parameter (as a string for flexibility).
    /// In the future we may add a parsed schema type.
    pub schema: String,
}

impl SkillDefinition {
    /// Creates a new minimal SkillDefinition.
    pub fn new(
        name: impl Into<String>,
        owner_system: impl Into<String>,
        description: impl Into<String>,
        version: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            description: description.into(),
            version: version.into(),
            owner_system: owner_system.into(),
            inputs: Vec::new(),
            outputs: Vec::new(),
            success_criteria: Vec::new(),
            tags: Vec::new(),
            metadata: HashMap::new(),
            instructions: None,
            depends_on: Vec::new(),
            requires_tools: Vec::new(),
        }
    }

    /// Returns a stable identifier combining name + version.
    pub fn id(&self) -> String {
        format!("{}@{}", self.name, self.version)
    }

    /// Returns a short name suitable for logging and display.
    pub fn short_name(&self) -> String {
        format!("{}@{}", self.name, self.version)
    }

    /// Builder-style method to add an input parameter.
    pub fn with_input(mut self, name: impl Into<String>, description: impl Into<String>, required: bool, schema: impl Into<String>) -> Self {
        self.inputs.push(SkillParameter {
            name: name.into(),
            description: description.into(),
            required,
            schema: schema.into(),
        });
        self
    }

    /// Builder-style method to add an output parameter.
    pub fn with_output(mut self, name: impl Into<String>, description: impl Into<String>, schema: impl Into<String>) -> Self {
        self.outputs.push(SkillParameter {
            name: name.into(),
            description: description.into(),
            required: true,
            schema: schema.into(),
        });
        self
    }

    /// Adds a success criterion.
    pub fn with_success_criterion(mut self, criterion: impl Into<String>) -> Self {
        self.success_criteria.push(criterion.into());
        self
    }

    /// Attempts to parse a `SkillDefinition` from a markdown string with YAML frontmatter.
    ///
    /// Expected format:
    /// ```markdown
    /// ---
    /// name: evidence_grading
    /// version: "1.0.0"
    /// owner_system: research
    /// description: ...
    /// ---
    ///
    /// ## Instructions
    /// ...
    /// ```
    pub fn from_frontmatter_markdown(content: &str) -> anyhow::Result<Self> {
        let content = content.trim_start();

        if !content.starts_with("---") {
            return Err(anyhow::anyhow!("Skill markdown must start with '---' frontmatter"));
        }

        let rest = &content[3..];
        let Some(end) = rest.find("\n---") else {
            return Err(anyhow::anyhow!("Could not find closing '---' for frontmatter"));
        };

        let frontmatter = &rest[..end];
        let body = &rest[end + 4..].trim_start();

        let mut definition: SkillDefinition = serde_yaml::from_str(frontmatter)?;

        // Attach the body as instructions if none was explicitly provided
        if definition.instructions.is_none() && !body.is_empty() {
            definition.instructions = Some(body.to_string());
        }

        Ok(definition)
    }

    /// Load a `SkillDefinition` from a file path (expects SKILL.md style with YAML frontmatter).
    pub fn from_file(path: impl AsRef<std::path::Path>) -> anyhow::Result<Self> {
        let content = std::fs::read_to_string(path)?;
        Self::from_frontmatter_markdown(&content)
    }
}

/// A simple executable skill backed by a `SkillDefinition` and a closure.
///
/// Useful for quick skills or during early development.
pub struct SimpleSkill<F> {
    definition: SkillDefinition,
    executor: F,
}

impl<F> SimpleSkill<F>
where
    F: Fn(&mut SkillContext, serde_json::Value) -> anyhow::Result<serde_json::Value> + Send + Sync,
{
    pub fn new(definition: SkillDefinition, executor: F) -> Self {
        Self { definition, executor }
    }
}

#[async_trait::async_trait]
impl<F> Skill for SimpleSkill<F>
where
    F: Fn(&mut SkillContext, serde_json::Value) -> anyhow::Result<serde_json::Value> + Send + Sync,
{
    fn definition(&self) -> &SkillDefinition {
        &self.definition
    }

    async fn execute(
        &self,
        context: &mut SkillContext,
        input: serde_json::Value,
    ) -> anyhow::Result<serde_json::Value> {
        (self.executor)(context, input)
    }
}

/// A more structured skill that executes a sequence of steps.
///
/// This is the beginning of the "small typed state machine / sub-orchestration"
/// model. Each step can be a function that receives the current context + accumulated state.
pub struct ProceduralSkill {
    definition: SkillDefinition,
    steps: Vec<Box<dyn Fn(&mut SkillContext, &mut serde_json::Value) -> anyhow::Result<()> + Send + Sync>>,
}

impl ProceduralSkill {
    pub fn new(definition: SkillDefinition) -> Self {
        Self {
            definition,
            steps: Vec::new(),
        }
    }

    pub fn add_step<F>(mut self, step: F) -> Self
    where
        F: Fn(&mut SkillContext, &mut serde_json::Value) -> anyhow::Result<()> + Send + Sync + 'static,
    {
        self.steps.push(Box::new(step));
        self
    }
}

#[async_trait::async_trait]
impl Skill for ProceduralSkill {
    fn definition(&self) -> &SkillDefinition {
        &self.definition
    }

    async fn execute(
        &self,
        context: &mut SkillContext,
        mut input: serde_json::Value,
    ) -> anyhow::Result<serde_json::Value> {
        for step in &self.steps {
            step(context, &mut input)?;
        }
        Ok(input)
    }
}

/// The core executable Skill trait.
///
/// Skills are owned and evolved by a specific agent system.
/// They can maintain small internal state during execution and interact
/// with the broader AgentForge runtime via `SkillContext`.
#[async_trait::async_trait]
pub trait Skill: Send + Sync {
    /// Returns the declarative definition for this skill.
    fn definition(&self) -> &SkillDefinition;

    /// Execute the skill.
    ///
    /// The skill receives a `SkillContext` which gives it controlled access
    /// to memory, tools, LLM calls, and the ability to spawn sub-work.
    async fn execute(
        &self,
        context: &mut SkillContext,
        input: serde_json::Value,
    ) -> anyhow::Result<serde_json::Value>;
}
