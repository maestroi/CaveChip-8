use std::path::Path;

#[test]
fn github_actions_workflow_exists_and_runs_fmt_clippy_test_build() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let wf_dir = root.join(".github/workflows");
    let mut workflows: Vec<_> = std::fs::read_dir(&wf_dir)
        .map(|rd| rd.filter_map(|e| e.ok()).collect())
        .unwrap_or_default();
    assert!(
        !workflows.is_empty(),
        "no workflows found in .github/workflows"
    );
    let mut text = String::new();
    for wf in workflows.drain(..) {
        text.push_str(&std::fs::read_to_string(wf.path()).unwrap());
    }
    for needle in ["fmt", "clippy", "test", "build"] {
        assert!(text.contains(needle), "workflow missing {needle}");
    }
}
