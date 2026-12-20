#[test]
fn parses_env_as_plain_task_name() {
    let parsed = parse_task_file(
        "env:\n  NAME: value\nrun:\n  echo hi\n",
        Path::new("cjtasks"),
    )
    .expect("parse env task");

    assert_eq!(parsed.task_order, vec!["env", "run"]);
    assert_eq!(parsed.tasks["env"][0].text, "NAME: value");
}
