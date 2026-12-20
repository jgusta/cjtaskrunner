#[test]
fn task_arguments_bind_locally_and_restore_previous_values() {
    let dir = test_path("task-argument-bindings");
    fs::create_dir_all(&dir).expect("mkdir");
    let parsed = parse_task_file(
        "show (VALUE):\n  @shell printf '%s' $VALUE > value.txt\n",
        Path::new("cjtasks"),
    )
    .expect("parse");
    let mut env = minimal_env();
    env.vars.insert("VALUE".to_string(), "parent".to_string());

    let code = run_task_with_arguments_from_dir(
        &dir,
        &parsed,
        "show",
        &["child value".to_string()],
        &mut env,
    )
    .expect("run");

    assert_eq!(code, 0);
    assert_eq!(
        fs::read_to_string(dir.join("value.txt")).expect("value output"),
        "child value"
    );
    assert_eq!(env.vars["VALUE"], "parent");
    fs::remove_dir_all(dir).expect("cleanup");
}
