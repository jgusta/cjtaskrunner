#[test]
fn lsp_analyzes_task_arguments_without_changing_symbol_names() {
    let analysis = analyze(
        r#"deploy (TARGET, TAG):
  @desc deploy a release
  true
release:
  publish (REGISTRY):
    true
"#,
    );

    assert!(
        analysis.diagnostics.is_empty(),
        "unexpected diagnostics: {:?}",
        analysis.diagnostics
    );
    assert!(analysis.tasks.contains_key("deploy"));
    assert!(analysis.tasks.contains_key("release:publish"));
    assert!(analysis.variables.contains("TARGET"));
    assert!(analysis.variables.contains("TAG"));
    assert!(analysis.variables.contains("REGISTRY"));

    let symbols = document_symbols(&analysis);
    assert_eq!(symbols[0].name, "deploy");
    assert_eq!(symbols[1].name, "release");
    assert_eq!(
        symbols[1].children.as_ref().expect("release children")[0].name,
        "release:publish"
    );
}
