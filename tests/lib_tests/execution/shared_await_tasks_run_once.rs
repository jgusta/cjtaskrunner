#[test]
fn shared_await_tasks_run_once() {
    let dir = test_path("await-tasks-dedupe");
    fs::create_dir_all(&dir).expect("mkdir");
    let parsed = parse_task_file(
        r#"root:
  @await left right
left:
  @await shared
right:
  @await shared
shared:
  @shell printf x >> count.txt
"#,
        Path::new("cjtasks"),
    )
    .expect("parse");
    let mut env = minimal_env();

    let code = run_task_from_dir(&dir, &parsed, "root", &mut env).expect("run");

    assert_eq!(code, 0);
    assert_eq!(
        fs::read_to_string(dir.join("count.txt")).expect("count"),
        "x"
    );

    fs::remove_dir_all(dir).expect("cleanup");
}
