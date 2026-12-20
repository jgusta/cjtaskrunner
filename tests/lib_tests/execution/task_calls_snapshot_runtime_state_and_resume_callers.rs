#[test]
fn task_calls_snapshot_runtime_state_and_resume_callers() {
    let parsed = parse_task_file(
        r#"run:
  @set ORDER root
  @if true
    @set ORDER $ORDER-if
    @task child
    @set ORDER $ORDER-after-child
  @set ORDER $ORDER-after-if
  @shell printf "$ORDER" > order.txt
child:
  @set ORDER $ORDER-child
  @if true
    @task grandchild
  @set ORDER $ORDER-child-after
grandchild:
  @set ORDER $ORDER-grandchild
"#,
        Path::new("cjtasks"),
    )
    .expect("parse");
    let dir = test_path("nested-task-state");
    fs::create_dir_all(&dir).expect("mkdir");
    let mut env = minimal_env();

    let code = run_task_from_dir(&dir, &parsed, "run", &mut env).expect("run");
    assert_eq!(code, 0);
    assert_eq!(
        fs::read_to_string(dir.join("order.txt")).expect("order"),
        "root-if-after-child-after-if"
    );
    assert!(!env.vars.contains_key("ORDER"));

    fs::remove_dir_all(dir).expect("cleanup");
}
