#[test]
fn lsp_accepts_help_colon_block() {
    let analysis = analyze(
        r#"@help:
  Project help.

build:
  @help:
    Build help.
  true
"#,
    );

    assert!(
        analysis.diagnostics.is_empty(),
        "unexpected diagnostics: {:?}",
        analysis.diagnostics
    );
}
