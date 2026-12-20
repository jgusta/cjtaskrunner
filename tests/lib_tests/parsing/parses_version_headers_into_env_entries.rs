#[test]
fn parses_version_headers_into_env_entries() {
    let parsed = parse_task_file(
        "@version cli 0.1.0\n@version lsp 0.0.1-alpha.1\nshow:\n  @echo $VERSION_CLI $VERSION_LSP\n",
        Path::new("cjtasks"),
    )
    .expect("parse");

    assert_eq!(parsed.env.overrides["VERSION_CLI"], "0.1.0");
    assert_eq!(parsed.env.overrides["VERSION_LSP"], "0.0.1-alpha.1");
    assert_eq!(parsed.task_order, vec!["show"]);
}
