#[test]
fn lsp_allows_env_and_help_task_names() {
    let analysis = analyze(
        r#"env:
  echo env
help:
  echo help
"#,
    );

    assert!(analysis.diagnostics.is_empty());
    assert!(analysis.tasks.contains_key("env"));
    assert!(analysis.tasks.contains_key("help"));
}
