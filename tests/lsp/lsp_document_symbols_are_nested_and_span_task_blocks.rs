#[test]
fn lsp_document_symbols_are_nested_and_span_task_blocks() {
    let analysis = analyze(
        r#"build:
  @desc build tasks
  dev:
    @desc build development assets
    true
  docs:
    @desc build docs
    true
test:
  true
"#,
    );
    let symbols = document_symbols(&analysis);

    assert_eq!(symbols.len(), 2);
    assert_eq!(symbols[0].name, "build");
    assert_eq!(symbols[0].range.start.line, 0);
    assert_eq!(symbols[0].range.end.line, 8);
    let children = symbols[0].children.as_ref().expect("build children");
    assert_eq!(children.len(), 2);
    assert_eq!(children[0].name, "build:dev");
    assert_eq!(children[0].range.start.line, 2);
    assert_eq!(children[0].range.end.line, 5);
    assert_eq!(children[1].name, "build:docs");
    assert_eq!(children[1].range.start.line, 5);
    assert_eq!(children[1].range.end.line, 8);
    assert_eq!(symbols[1].name, "test");
    assert!(symbols[1].children.is_none());
}
