#[test]
fn lsp_analyzes_nested_task_blocks() {
    let analysis = analyze(
        r#"build:
  @desc build tasks
  dev:
    @desc build development assets
    true
"#,
    );

    assert!(
        analysis.diagnostics.is_empty(),
        "unexpected diagnostics: {:?}",
        analysis.diagnostics
    );
    assert!(analysis.tasks.contains_key("build"));
    assert!(analysis.tasks.contains_key("build:dev"));
    assert_eq!(
        analysis.tasks["build"].description.as_deref(),
        Some("build tasks")
    );
    assert_eq!(
        analysis.tasks["build:dev"].description.as_deref(),
        Some("build development assets")
    );
}
