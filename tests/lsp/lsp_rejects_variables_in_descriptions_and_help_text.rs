#[test]
fn lsp_rejects_variables_in_descriptions_and_help_text() {
    let analysis = analyze(
        r#"@help:
  Home is $HOME
build:
  @desc build $TARGET
  @help:
    Missing: ${NAME?fallback}
  true
literal:
  @desc Literal \${NAME}
  @help:
    Literal \$HOME
  true
"#,
    );

    let messages = analysis
        .diagnostics
        .iter()
        .map(|diagnostic| diagnostic.message.as_str())
        .collect::<Vec<_>>();
    assert_eq!(
        messages
            .iter()
            .filter(|message| message.contains("text cannot contain variables"))
            .count(),
        3
    );
    assert!(!analysis.variables.contains("HOME"));
    assert!(!analysis.variables.contains("TARGET"));
    assert!(!analysis.variables.contains("NAME"));
    assert_eq!(
        analysis.tasks["literal"].description.as_deref(),
        Some("Literal ${NAME}")
    );
}
