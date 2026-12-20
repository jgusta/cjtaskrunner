#[test]
fn task_exports_update_calling_context() {
    let parsed = parse_task_file(
        r#"run:
  @set LOCAL parent
  @task child
  @shell printf "$LOCAL:$SHARED" > state.txt
child:
  @set LOCAL child
  @export SHARED child
"#,
        Path::new("cjtasks"),
    )
    .expect("parse");
    let dir = test_path("task-export-state");
    fs::create_dir_all(&dir).expect("mkdir");
    let mut env = minimal_env();

    let code = run_task_from_dir(&dir, &parsed, "run", &mut env).expect("run");
    assert_eq!(code, 0);
    assert_eq!(
        fs::read_to_string(dir.join("state.txt")).expect("state"),
        "parent:child"
    );
    assert_eq!(env.exported_values()["SHARED"], "child");

    fs::remove_dir_all(dir).expect("cleanup");
}
