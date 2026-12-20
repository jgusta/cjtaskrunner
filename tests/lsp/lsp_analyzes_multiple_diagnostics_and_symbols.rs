#[test]
fn lsp_analyzes_multiple_diagnostics_and_symbols() {
    let analysis = analyze(
        r#"@env:
  NAME: one
  NAME?: two
build:
  @task test
  @unknown
test:
  true
"#,
    );

    assert!(analysis.tasks.contains_key("build"));
    assert!(analysis.tasks.contains_key("test"));
    assert!(analysis.variables.contains("NAME"));
    assert!(analysis
        .diagnostics
        .iter()
        .any(|diag| diag.message.contains("duplicate env entry")));
    assert!(analysis
        .diagnostics
        .iter()
        .any(|diag| diag.message.contains("unknown directive")));
}
