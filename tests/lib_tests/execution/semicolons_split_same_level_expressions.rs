#[test]
fn semicolons_split_same_level_expressions() {
    let parsed = parse_task_file(
        "run:\n  @set MODE prod; @if $MODE == prod\n    true\n",
        Path::new("cjtasks"),
    )
    .expect("parse");

    let lines = &parsed.tasks["run"];
    assert_eq!(lines.len(), 3);
    assert_eq!(lines[0].text, "@set MODE prod");
    assert_eq!(lines[1].text, "@if $MODE == prod");
    assert_eq!(lines[2].text, "true");
}
