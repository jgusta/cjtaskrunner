#[test]
fn lsp_reports_invalid_task_argument_declarations() {
    let analysis = analyze(
        r#"bad (FIRST SECOND):
  true
duplicate (VALUE, VALUE):
  true
"#,
    );

    let messages = analysis
        .diagnostics
        .iter()
        .map(|diagnostic| diagnostic.message.as_str())
        .collect::<Vec<_>>();
    assert!(messages
        .iter()
        .any(|message| message.contains("task arguments must be separated by commas")));
    assert!(messages
        .iter()
        .any(|message| message.contains("duplicate task argument 'VALUE'")));
}
