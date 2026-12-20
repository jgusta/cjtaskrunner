#[test]
fn formats_taskfile_source_without_ast() {
    let source =
        "@env:\t\n\tNAME: value\t\ndeploy ( TARGET ,TAG ):\n   @desc build\t\n\tcargo build\t\n\n";
    let formatted = format_taskfile_source(source);
    assert_eq!(
        formatted,
        "@env:\n  NAME: value\ndeploy (TARGET, TAG):\n  @desc build\n  cargo build\n\n"
    );
}
