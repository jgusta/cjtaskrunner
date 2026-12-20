#[test]
fn lsp_joins_continuations_before_checking_shell_env_prefixes() {
    let analysis = analyze(
        "install:\n  npm_config_runtime=electron \\\n  npm_config_target=9.4.4 \\\n  npm install\ncheck:\n  RUST_LOG=debug cargo test\n",
    );

    let messages = analysis
        .diagnostics
        .iter()
        .map(|diagnostic| diagnostic.message.as_str())
        .collect::<Vec<_>>();
    assert_eq!(messages.len(), 2);
    assert!(messages
        .iter()
        .any(|message| message.contains("NAME=value command prefixes")));
    assert!(messages
        .iter()
        .all(|message| message.contains("@shell") && message.contains("@export")));
}
