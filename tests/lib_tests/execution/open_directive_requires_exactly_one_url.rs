#[test]
fn open_directive_requires_exactly_one_url() {
    let dir = test_path("open-args");
    fs::create_dir_all(&dir).expect("mkdir");
    let missing = parse_task_file("run:\n  @open\n", Path::new("cjtasks")).expect("parse");
    let mut env = minimal_env();
    let err = run_task_from_dir(&dir, &missing, "run", &mut env)
        .expect_err("@open missing url should fail");
    assert!(err.to_string().contains("@open expects exactly one URL"));

    let extra = parse_task_file(
        "run:\n  @open https://example.com extra\n",
        Path::new("cjtasks"),
    )
    .expect("parse");
    let mut env = minimal_env();
    let err =
        run_task_from_dir(&dir, &extra, "run", &mut env).expect_err("@open extra args should fail");
    assert!(err.to_string().contains("@open expects exactly one URL"));

    fs::remove_dir_all(dir).expect("cleanup");
}
