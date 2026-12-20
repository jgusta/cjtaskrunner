#[test]
fn accepts_tabs_when_the_file_uses_tabs_consistently() {
    let parsed = parse_task_file(
        "@env:\n\tNAME: value\nrun:\n\t@help:\n\t\tRun help.\n\t@echo $NAME\n",
        Path::new("cjtasks"),
    )
    .expect("tab-indented taskfile");

    assert_eq!(parsed.env.overrides["NAME"], "value");
    assert_eq!(parsed.task_help["run"], "Run help.");
    assert_eq!(parsed.tasks["run"][0].indent, 2);
    assert_eq!(parsed.tasks["run"][0].text, "@echo $NAME");
}
