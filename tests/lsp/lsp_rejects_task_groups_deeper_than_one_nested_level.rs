#[test]
fn lsp_rejects_task_groups_deeper_than_one_nested_level() {
    let analysis = analyze(
        r#"build:
  dev:
    fast:
      true
"#,
    );

    assert!(analysis
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.message.contains("limited to one level")));
}
