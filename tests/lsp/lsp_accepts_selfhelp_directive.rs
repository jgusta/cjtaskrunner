#[test]
fn lsp_accepts_selfhelp_directive() {
    let analysis = analyze(
        r#"cli:
  @desc cli commands
  @help:
    CLI help.
  @selfhelp
"#,
    );

    assert!(
        analysis.diagnostics.is_empty(),
        "unexpected diagnostics: {:?}",
        analysis.diagnostics
    );
}
