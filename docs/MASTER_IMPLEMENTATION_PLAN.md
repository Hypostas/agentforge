# AgentForge — Master Implementation Plan

**Status:** Living Document  
**Last Updated:** [Current Date]  
**Owner:** Iris (with Josh)  
**Purpose:** Single source of truth for the entire AgentForge build effort.

This document contains:
- The overall vision and strategy
- All major workstreams
- The Hermes Port (as one major workstream)
- The current active phase (Skills + Self-Improvement)
- Detailed, actionable tasks
- Decision log

---

## 1. Executive Summary & Current Focus

**Product Goal:** Build a reliable, subscription-based multi-agent orchestration platform with 5 high-quality specialized agent systems (Research, Coding, Investigation, Long-Running Operator, Multi-Step Workflow).

**Current Active Focus (as of this update):**  
**Hermes Skills & Self-Improvement Foundation** — Building the core skill/procedure system that will allow the 5 agent systems to own, version, execute, and eventually improve their own high-quality procedures.

**Overall Philosophy:**
- Reliability and specialization first (unlike a generalist agent).
- Strong contracts and structure.
- Learn from strong existing implementations (Hermes) but adapt them to AgentForge’s needs.
- Foundation before self-improvement loops.

---

## 2. Major Workstreams

### 2.1 Hermes Port (Major Strategic Workstream)
Goal: Import and adapt the best ideas from Hermes (especially around auth flexibility and skills/self-improvement) into AgentForge.

**Current Sub-Phases:**

- **Phase 0: Auth & Model Access Foundation** — Largely Complete
  - xAI Grok OAuth (Hermes-compatible)
  - Encrypted local storage + auto-refresh
  - Initial `ModelProviderProfile` + `CredentialStore` abstraction

- **Phase 1: Skills & Self-Improvement Foundation** — **Current Active Phase**
  - See detailed breakdown in Section 3

- Future Hermes phases (not yet started):
  - Memory & Context Engine patterns
  - Trajectory capture & analysis
  - Broader self-improvement loop
  - Tool/execution environment ideas worth stealing

### 2.2 Core Platform
- Orchestrator (task-centric execution loop)
- Memory layer
- Tool system & registry
- Model routing & LLM client abstraction
- Observability & tracing
- State management & reliability

### 2.3 The 5 Specialized Agent Systems
- Research Agent
- Autonomous Coding Agent
- Investigation Agent
- Long-Running Operator
- Multi-Step Workflow Agent

Each system should eventually own high-quality, versioned skills/procedures.

### 2.4 Product & Distribution Layer
- CLI
- HTTP API / Server
- Hosted SaaS experience
- Local-first experience
- Billing, auth, projects, etc.

### 2.5 Long-term / Future
- Self-improving agent systems
- Advanced memory & consolidation
- Multi-agent collaboration patterns
- Evaluation & reliability frameworks

---

## 3. Current Active Phase: Skills & Self-Improvement Foundation (Phase 1 of Hermes Port)

**Goal:** Give each of the 5 agent systems the ability to own, define, execute, version, and eventually improve their own high-quality procedures (called **Skills**).

**Guiding Principles:**
- Skills are primarily **owned by the specialized agent systems** (not one giant flat namespace).
- Strong structure and contracts from day one.
- Support markdown-based definitions (`SKILL.md`) for human + future agent authoring.
- Execution model supports real sub-orchestration / state machines (not just prompts).
- Foundation must be solid before we add agent-driven creation and self-improvement.

### 3.1 Detailed Tasks — Skills Foundation

**Status Legend:** Todo | In Progress | Done | Blocked

| # | Task | Status | Notes / Acceptance Criteria |
|---|------|--------|-----------------------------|
| 1 | Define `SkillDefinition` (rich, versioned, serializable) | Done | Includes name, version, owner_system, inputs/outputs, success_criteria, instructions, tags, etc. |
| 2 | Support loading `SkillDefinition` from markdown (frontmatter + body) | Done | `from_frontmatter_markdown()` + `from_file()` implemented |
| 3 | Define `Skill` trait + executable forms (`SimpleSkill`, `ProceduralSkill`) | Done | Basic versions exist |
| 4 | Design & implement `SkillContext` (full power: memory, tools, LLM, subtask spawning, local state) | In Progress | Context struct exists; needs cleaner construction + real wiring |
| 5 | Implement `SkillRegistry` with per-system ownership semantics | Done | Basic version exists; needs versioning + lookup improvements |
| 6 | Wire `SkillRegistry` into all 5 agent systems | In Progress | All 5 now have the field + example registration. Real usage only in Research so far |
| 7 | Create `load_skills_from_dir()` helper | Done | Basic implementation added |
| 8 | Add basic `Trajectory` type + capture | Done | Type exists; basic capture started in Research |
| 9 | Make `SkillContext` construction ergonomic from within agent systems | Todo | Currently still somewhat manual |
| 10 | Wire real skill execution (with proper context) into ResearchAgent main flow | In Progress | Placeholder call exists |
| 11 | Add at least one meaningful multi-step skill using `ProceduralSkill` | Todo |  |
| 12 | Define clear integration pattern between Skills and existing `Tool` + `Orchestrator` | Todo |  |
| 13 | Support cross-cutting skills (skills usable by multiple systems) | Todo |  |
| 14 | Basic disk persistence for skills (beyond just loading definitions) | Todo |  |

### 3.2 Self-Improvement Loop (Lightweight Skeleton)

This is intentionally after the foundation.

**High-level vision:**
- Systems capture trajectories of successful runs.
- Analyze trajectories to propose new or improved skills.
- Proposed skills go through a review/approval step before being promoted.
- Skills are versioned and can be deprecated.

**Tasks:**
- Define `Trajectory` storage format and persistence (basic file/JSONL for now)
- Add ability for an agent system to log a completed run as a trajectory
- Create a simple “propose skill from trajectory” interface (even if manual at first)
- Add review/approval concepts for new skills

---

## 4. Decision Log (Important Architectural Choices)

- Skills are primarily owned by the 5 specialized systems (not a global flat namespace).
- We use **Skill** as the term (widely understood).
- Execution model leans toward structured / state-machine style rather than pure prompt-based.
- Markdown (`SKILL.md`) is the preferred definition format for humans and future agent creation.
- We are doing **foundation first** before heavy self-improvement logic.

---

## 5. Open Questions & Blockers

- How should `SkillContext` be constructed cleanly from within each agent system long-term?
- What is the exact relationship between a `Skill` and the existing `Tool` trait?
- How much structure should we enforce in a `SKILL.md` file vs letting it be free-form instructions?

---

## 6. How to Use This Document

- This is the **master plan**.
- When working on AgentForge, always start by checking this file for current priority.
- Update this document as tasks are completed or priorities shift.
- Only escalate to Josh for real architectural forks or when this plan itself needs major revision.

---

**Next Action (as of last update):**  
Continue knocking out the remaining Skills Foundation tasks (especially 9, 10, 11) while maintaining this master plan as the single source of truth.