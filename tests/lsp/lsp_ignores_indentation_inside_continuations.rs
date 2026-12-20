#[test]
fn lsp_ignores_indentation_inside_continuations() {
    let analysis =
        analyze("run:\n  @if true \\\n\t== true\n    echo output/\\\nchild:\n  echo done\n");
    assert!(
        analysis.diagnostics.is_empty(),
        "{:?}",
        analysis.diagnostics
    );
    assert_eq!(analysis.task_order, ["run"]);
}
