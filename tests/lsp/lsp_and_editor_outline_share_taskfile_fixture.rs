#[test]
fn lsp_and_editor_outline_share_taskfile_fixture() {
    let analysis = analyze(include_str!("../fixtures/outline.cjtasks"));

    assert!(
        analysis.diagnostics.is_empty(),
        "unexpected diagnostics: {:?}",
        analysis.diagnostics
    );
    assert_eq!(analysis.task_order, ["build", "build:dev", "help", "env"]);
    assert_eq!(
        analysis.tasks["build"].description.as_deref(),
        Some("build tasks")
    );
    assert_eq!(
        analysis.tasks["build:dev"].description.as_deref(),
        Some("build dev assets")
    );
}
