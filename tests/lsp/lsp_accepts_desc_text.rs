#[test]
fn lsp_accepts_desc_text() {
    let analysis = analyze(
        r#"build:
  @desc build project
  true
"#,
    );

    assert!(
        analysis.diagnostics.is_empty(),
        "unexpected diagnostics: {:?}",
        analysis.diagnostics
    );
}
