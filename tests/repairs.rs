use lau_agent_shell::*;

fn practised() -> AgentShell {
    let mut a = AgentShell::new("a", "r");
    for _ in 0..30 {
        a.predict(1.0, 1.0);
        a.observe(0.5, 0.9);
    }
    a
}

#[test]
fn an_accurate_agent_becomes_stable() {
    assert_eq!(practised().state.phase, AgentPhase::Stable);
}

#[test]
fn a_dissolved_agent_stays_dissolved() {
    let mut a = practised();
    a.dissolve();
    a.finish_dissolve();
    a.observe(0.5, 0.9);
    assert_eq!(a.state.phase, AgentPhase::Dissolved);
    a.dissolve();
    assert_eq!(a.state.phase, AgentPhase::Dissolved);
}

#[test]
fn speech_is_kept() {
    let mut a = AgentShell::new("a", "r");
    a.speak("hello");
    let out = serde_json::to_string(&a.flush_actions()).unwrap();
    assert!(out.contains("hello"), "{out}");
}

#[test]
fn a_nan_reading_does_not_break_saving() {
    let mut a = AgentShell::new("a", "r");
    a.observe(f64::NAN, 0.9);
    a.predict(f64::NAN, 1.0);
    a.teach("b", f64::INFINITY);
    let json = serde_json::to_string(&a).unwrap();
    let back: AgentShell = serde_json::from_str(&json).unwrap();
    assert_eq!(back.state.predictions_made, 0);
}
