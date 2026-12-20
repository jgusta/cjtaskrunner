#[test]
fn echo_clean_stop_and_status_chains() {
    let dir = test_path("fish-controls");
    fs::create_dir_all(&dir).expect("mkdir");
    fs::write(dir.join("stale.txt"), "stale").expect("stale");
    let parsed = parse_task_file(
        r#"run:
  false; @or
    @echo recovered
  @and
    @clean stale.txt
  @if-not-exists stale.txt
    @success
"#,
        Path::new("cjtasks"),
    )
    .expect("parse");
    let mut env = minimal_env();

    let code = run_task_from_dir(&dir, &parsed, "run", &mut env).expect("run");
    assert_eq!(code, 0);
    assert!(!dir.join("stale.txt").exists());

    let parsed =
        parse_task_file("run:\n  @stop nope\n  true\n", Path::new("cjtasks")).expect("parse");
    let code = run_task_from_dir(&dir, &parsed, "run", &mut env).expect("run");
    assert_eq!(code, 1);

    fs::remove_dir_all(dir).expect("cleanup");
}
