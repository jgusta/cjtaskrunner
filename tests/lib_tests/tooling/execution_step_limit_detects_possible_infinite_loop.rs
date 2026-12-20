#[test]
fn execution_step_limit_detects_possible_infinite_loop() {
    let dir = test_path("step-limit");
    fs::create_dir_all(&dir).expect("mkdir");
    let parsed = parse_task_file("run:\n  true\n", Path::new("cjtasks")).expect("parse");
    let mut env = minimal_env();
    env.steps = MAX_EXECUTION_STEPS;

    let err =
        run_task_from_dir(&dir, &parsed, "run", &mut env).expect_err("step limit should fail");
    assert!(err.to_string().contains("possible infinite loop"));

    fs::remove_dir_all(dir).expect("cleanup");
}
