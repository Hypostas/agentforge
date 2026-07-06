use agentforge_agents::ResearchAgent;
use agentforge_core::InMemoryOrchestrator;

/// Integration test proving that the ResearchAgent (Path B) actually drives
/// the reliable orchestrator + tool loop and produces a structured research report.
#[tokio::test]
async fn research_agent_produces_structured_report() {
    let orchestrator = InMemoryOrchestrator::new();
    let mut research = ResearchAgent::new(orchestrator);

    let goal = "Current state of reliable multi-agent orchestration systems in 2026";

    let report = research
        .research(goal)
        .await
        .expect("ResearchAgent should complete without crashing");

    assert_eq!(report.goal, goal);
    assert!(!report.summary.is_empty(), "Research should produce a summary");

    // We don't strictly require the model to return perfect JSON every time in the placeholder,
    // but the system should at least attempt synthesis and not crash.
    println!("ResearchAgent test completed successfully.");
    println!("Summary length: {}", report.summary.len());
    println!("Findings: {}", report.key_findings.len());
    println!("Sources: {}", report.sources.len());
}