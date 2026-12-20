#[test]
fn nested_task_cycle_reports_inner_call_chain() {
    let parsed = parse_task_file(
        r#"root:
  @task alpha
alpha:
  @if true
    @task beta
beta:
  @task gamma
gamma:
  @task alpha
"#,
        Path::new("cjtasks"),
    )
    .expect("parse");
    let dir = test_path("nested-task-cycle");
    fs::create_dir_all(&dir).expect("mkdir");
    let mut env = minimal_env();

    let err =
        run_task_from_dir(&dir, &parsed, "root", &mut env).expect_err("nested cycle should fail");
    assert!(err
        .to_string()
        .contains("recursive @task cycle detected: alpha -> beta -> gamma -> alpha"));

    fs::remove_dir_all(dir).expect("cleanup");
}
