#[test]
fn lsp_validates_if_membership_conditions() {
    let valid = analyze(
        r#"run:
  @if-in $TARGET linux "mac os" windows
    true
  @if-not-in staging dev prod
    true
"#,
    );
    assert!(
        valid.diagnostics.is_empty(),
        "unexpected diagnostics: {:?}",
        valid.diagnostics
    );

    let invalid = analyze(
        r#"run:
  @if-in prod
    true
"#,
    );
    assert!(invalid.diagnostics.iter().any(|diagnostic| diagnostic
        .message
        .contains("@if-in expects '<needle> <candidate>...'")));
}
