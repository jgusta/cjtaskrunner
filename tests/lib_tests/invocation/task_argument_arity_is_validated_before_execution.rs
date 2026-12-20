#[test]
fn task_argument_arity_is_validated_before_execution() {
    let dir = test_path("task-argument-arity");
    fs::create_dir_all(&dir).expect("mkdir");
    let parsed = parse_task_file(
        "plain:\n  true\nplain:child:\n  true\ndeploy (TARGET, TAG):\n  true\n",
        Path::new("cjtasks"),
    )
    .expect("parse");
    let mut env = minimal_env();

    let missing =
        run_task_with_arguments_from_dir(&dir, &parsed, "deploy", &["prod".to_string()], &mut env)
            .expect_err("missing argument should fail");
    assert!(missing
        .to_string()
        .contains("task 'deploy' expects 2 arguments, received 1"));

    let extra =
        run_task_with_arguments_from_dir(&dir, &parsed, "plain", &["child".to_string()], &mut env)
            .expect_err("unexpected argument should fail");
    assert!(extra
        .to_string()
        .contains("task 'plain' expects 0 arguments, received 1"));
    assert!(extra.to_string().contains("Did you mean `plain:child`?"));

    let unrelated =
        run_task_with_arguments_from_dir(&dir, &parsed, "plain", &["other".to_string()], &mut env)
            .expect_err("unrelated argument should fail");
    assert!(!unrelated.to_string().contains("Did you mean"));

    fs::remove_dir_all(dir).expect("cleanup");
}
