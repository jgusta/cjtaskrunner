#[test]
fn lsp_rejects_late_header_entries() {
    let analysis = analyze(
        r#"run:
  true
@env:
  NAME: value
@version cli 0.1.0
"#,
    );

    assert!(analysis
        .diagnostics
        .iter()
        .any(|diag| diag.message.contains("@env: must appear before tasks")));
    assert!(analysis
        .diagnostics
        .iter()
        .any(|diag| diag.message.contains("@version must appear before tasks")));
}
