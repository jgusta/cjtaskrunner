#[test]
fn lsp_accepts_consistent_tabs_and_rejects_mixed_indentation() {
    let tabs = analyze("run:\n\t@echo tabbed\n");
    assert!(
        tabs.diagnostics.is_empty(),
        "unexpected diagnostics: {:?}",
        tabs.diagnostics
    );
    assert!(tabs.tasks.contains_key("run"));

    let mixed = analyze("run:\n  @echo spaces\n\t@echo tabs\n");
    assert!(mixed
        .diagnostics
        .iter()
        .any(|diag| diag.message.contains("cj --format")));
}
