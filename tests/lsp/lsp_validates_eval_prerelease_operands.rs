#[test]
fn lsp_validates_eval_prerelease_operands() {
    let analysis = analyze(
        "@version app 1.2.3\nbump (OP):\n  @eval pre app beta\n  @eval $OP app beta\n  @eval pre app\n  @eval patch app beta\n",
    );
    let lines: Vec<_> = analysis
        .diagnostics
        .iter()
        .map(|diagnostic| diagnostic.range.start.line)
        .collect();
    assert_eq!(lines, [4, 5]);
}
