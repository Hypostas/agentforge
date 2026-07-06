//! AgentForge Agent Systems
//!
//! The five core V1 agent systems as first-class pluggable modules.
//! Each system specializes in a distinct reliable behavior pattern.

pub mod research;
pub mod coding;
pub mod investigation;
pub mod long_running;
pub mod workflow;
pub mod skills;

pub use research::{ResearchAgent, ResearchCapable, ResearchReport, Finding, Source, EvidenceGrade};
pub use coding::{CodingAgent, CodingCapable};
pub use investigation::{InvestigationAgent, InvestigationCapable};
pub use long_running::{LongRunningOperator, LongRunningCapable};
pub use workflow::{MultiStepWorkflowAgent, WorkflowCapable};

pub use skills::{ProceduralSkill, SimpleSkill, Skill, SkillDefinition, SkillRegistry, Trajectory, simple_skill};
