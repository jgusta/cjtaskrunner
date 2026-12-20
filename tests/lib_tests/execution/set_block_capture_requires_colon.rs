#[test]
fn set_block_capture_requires_colon() {
    let dir = test_path("capture-colon");
    fs::create_dir_all(&dir).expect("mkdir");
    let parsed = parse_task_file(
        "run:\n  @set OUT\n    @echo captured\n",
        Path::new("cjtasks"),
    )
    .expect("parse");
    let mut env = minimal_env();

    let err =
        run_task_from_dir(&dir, &parsed, "run", &mut env).expect_err("missing colon should fail");
    assert!(err.to_string().contains("@set expects NAME and value"));

    fs::remove_dir_all(dir).expect("cleanup");
}
