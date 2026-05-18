# 90-Day MVP Plan — Agent Infrastructure Product

**Status:** Locked & Ready to Execute  
**Owner:** Josh  
**Date Created:** May 2026  
**Working Product Name:** AgentForge (temporary)

---

## Executive Summary

**Goal:** Build and launch a hosted, subscription-based platform that delivers **reliable multi-agent orchestration** + **5 high-quality, ready-made agent systems** for technical power users.

**Core Value Proposition:**  
High-quality, reliable agent systems that actually work in production — without users having to build and maintain everything themselves.

**Target in V1:** Technical power users (especially people already heavy on Grok + Claude).

**Business Model:** Subscription (Starter $39/mo + Pro $89/mo).

**Key Constraint:** High time availability until July 6, then limited evening time (~12-14 hours/week).

**Strategy:** Front-load the hardest technical work during the high-time window. Start building distribution on X from Week 1.

---

## Product Scope (V1)

### In Scope
- Hosted platform
- Reliable multi-agent orchestration engine
- 5 high-quality, ready-made agent systems
- Basic but solid observability & tracing
- Subscription billing foundation

### Out of Scope (V1)
- Marketplace
- Self-hosting
- Advanced evaluation framework
- Non-technical user experience
- Complex team/collaboration features

### The 5 Agent Systems (V1 Priority Order)
1. Research / Synthesis Agent
2. Autonomous Coding Agent
3. Investigation / Analysis Agent
4. Long-Running Operator
5. Multi-Step Workflow Agent

---

## Timeline & Phases

| Phase       | Timeframe              | Time Availability | Focus                                      | Primary Goal |
|-------------|------------------------|-------------------|--------------------------------------------|--------------|
| **Phase 0** | Now – Week 3           | High (full days)  | Foundation + Orchestration Core            | Build reliable engine |
| **Phase 1** | Week 4 – July 6        | High (full days)  | First 3 Agent Systems + Observability      | Ship real user value |
| **Phase 2** | July 7 – Day 60        | Limited (evenings)| Finish remaining systems + Polish          | Complete core V1 |
| **Phase 3** | Day 61 – Day 90        | Limited (evenings)| Distribution + Early Users + Validation    | Get real traction |

---

## Detailed 90-Day Plan

### Phase 0: Foundation (Now – Week 3)

**Goal:** Build a rock-solid orchestration and reliability layer before adding agent systems.

**Key Deliverables:**
- Multi-agent orchestration engine
  - Agent communication & handoffs
  - Shared memory (short-term + persistent)
  - Tool execution with retries and error handling
  - Multi-model routing (Grok + Claude + local)
  - State management + recovery
- Basic hosted platform (auth, projects, basic UI)
- Logging + tracing foundation
- Cost tracking hooks

**Week-by-Week Breakdown:**

**Week 1: Architecture & Core Primitives**
- Finalize technical architecture
- Build core orchestration primitives
- Set up project structure and hosting foundation
- Define memory model

**Week 2: Memory, Tools & Routing**
- Implement shared memory system
- Build tool execution framework
- Add multi-model routing
- Basic tracing and logging

**Week 3: Reliability & Platform Basics**
- Add state management and recovery
- Build simple project/workspace system
- Basic user auth and project isolation
- Internal testing of orchestration

**Exit Criteria:** Can run multi-agent workflows reliably with good visibility.

---

### Phase 1: First Agent Systems (Week 4 – July 6)

**Goal:** Ship the first three high-value agent systems while time is abundant.

**Priority Order:**

1. **Research / Synthesis Agent** (Week 4–5)
2. **Autonomous Coding Agent** (Week 5–6)
3. **Investigation / Analysis Agent** (Week 6 – July 6)

**Key Work:**
- Build each agent system on top of the orchestration engine
- Make them genuinely reliable (not demo-level)
- Add useful configuration options
- Integrate with observability layer
- Internal dogfooding

**By July 6 Target:**
- Working hosted platform
- 3 solid agent systems live
- Basic but usable observability

---

### Phase 2: Completion & Hardening (July 7 – ~Day 60)

**Goal:** Finish the product to a shippable V1 standard.

**Deliverables:**
- Long-Running Operator
- Multi-Step Workflow Agent
- Improved observability and debugging UX
- Better error handling, recovery, and cost controls
- Usage tracking for future billing

**Mindset:** Progress will be slower. Focus on **finishing and hardening** what was started in Phase 1 rather than adding new ambitious features.

---

### Phase 3: Distribution & Early Validation (Day 61 – Day 90)

**Goal:** Get the product in front of real technical users and validate demand.

**Key Activities:**
- Consistent X posting (minimum 4–5 times per week)
- Soft launch the platform
- Onboard 20–40 technical users
- Collect structured feedback
- Test pricing willingness (even at soft launch)

**Success Metrics:**
- At least 25 technical users have used the product meaningfully
- Clear understanding of what users value most
- Initial signal on willingness to pay

---

## X Posting & Distribution Strategy

Since you have zero audience, distribution is the highest-risk part of this plan.

**Core Principle:** Build in public with high signal, low noise.

### Recommended Posting Cadence
- **Until July 6:** 5–7 posts per week (mix of threads + short posts)
- **After July 6:** Minimum 4 high-quality posts per week

### Content Pillars (What to Post About)
1. Technical challenges in agent reliability and orchestration
2. Build-in-public updates on AgentForge
3. Insights from actually building and using complex agent systems
4. Comparisons between different models (Grok vs Claude) in agent workflows
5. Lessons from shipping real agent systems

### Support
I will help you with X posting strategy and content ideas going forward. We can review drafts or brainstorm threads as needed.

---

## Risks & Mitigations

| Risk                        | Likelihood | Mitigation |
|----------------------------|------------|----------|
| Over-scoping during high-time window | High | Strict weekly priorities + clear "out of scope" list |
| Slow progress after July 6 | Certain | Front-load difficult work now |
| Weak distribution          | Very High | Start X posting Week 1. Consistent cadence required |
| Building something people won’t pay for | Medium | Get users testing by Week 6–7 |
| Burnout                    | Medium | Protect evenings after July 6. Be realistic about pace |

---

## Success Metrics for the 90 Days

By Day 90, we want:

- A hosted platform with reliable orchestration
- At least 4 agent systems live (ideally all 5)
- Usable observability
- 25+ technical users actively using the product
- Early signal on pricing and demand

---

## Next Steps

1. Create the project directory and initial repo structure
2. Finalize technical architecture decisions
3. Begin Phase 0 (Week 1 priorities)
4. Start X posting rhythm

---

**Would you like me to now create the initial project structure and repo setup plan?**

Or do you want to review/adjust anything in this plan first before we start executing?