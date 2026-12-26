//! Rules about the project itself.

#[test]
fn both_ai_instruction_files_are_identical() {
    assert!(
        include_str!("../CLAUDE.md") == include_str!("../AGENTS.md"),
        "CLAUDE.md and AGENTS.md differ; copy the newer one over the other"
    );
}
