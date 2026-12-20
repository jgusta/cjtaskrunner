#[test]
fn lsp_accepts_version_headers_and_bump_directives() {
    let analysis = analyze(
        r#"@version cli 0.1.0
@version lsp 0.0.1-alpha.1
bump:
  @patch cli
  @set NAME cli
  @patch $NAME
  @pre lsp beta.
  @if-bumped
    @echo bumped
  @if-not-bumped
    @echo none
  @if-patch cli
    @echo bumped level
  @if-not-patch lsp
    @echo lsp was not patched
  @if-not-version cli < 0.1.0
    @echo cli is not below 0.1.0
  @echo $VERSION_CLI $VERSION_LSP
"#,
    );

    assert!(
        analysis.diagnostics.is_empty(),
        "unexpected diagnostics: {:?}",
        analysis.diagnostics
    );
    assert!(analysis.variables.contains("VERSION_CLI"));
    assert!(analysis.variables.contains("VERSION_LSP"));
    assert!(analysis.variables.contains("NAME"));
}
