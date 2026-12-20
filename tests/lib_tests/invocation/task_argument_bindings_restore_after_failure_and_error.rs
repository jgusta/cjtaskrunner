#[test]
fn task_argument_bindings_restore_after_failure_and_error() {
    let dir = test_path("task-argument-restore");
    fs::create_dir_all(&dir).expect("mkdir");
    let parsed = parse_task_file(
        "fails (VALUE):\n  @fail\nerrors (VALUE):\n  @unknown\n",
        Path::new("cjtasks"),
    )
    .expect("parse");
    let mut env = minimal_env();
    env.vars.insert("VALUE".to_string(), "parent".to_string());

    let code =
        run_task_with_arguments_from_dir(&dir, &parsed, "fails", &["child".to_string()], &mut env)
            .expect("run failure");
    assert_eq!(code, 1);
    assert_eq!(env.vars["VALUE"], "parent");

    let err =
        run_task_with_arguments_from_dir(&dir, &parsed, "errors", &["child".to_string()], &mut env)
            .expect_err("run error");
    assert!(err.to_string().contains("unknown directive"));
    assert_eq!(env.vars["VALUE"], "parent");

    fs::remove_dir_all(dir).expect("cleanup");
}
