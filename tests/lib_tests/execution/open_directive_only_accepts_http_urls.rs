#[test]
fn open_directive_only_accepts_http_urls() {
    let dir = test_path("open-url-scheme");
    fs::create_dir_all(&dir).expect("mkdir");
    let parsed = parse_task_file(
        "run:\n  @open file:///tmp/report.html\n",
        Path::new("cjtasks"),
    )
    .expect("parse");
    let mut env = minimal_env();

    let err = run_task_from_dir(&dir, &parsed, "run", &mut env)
        .expect_err("@open non-http url should fail");

    assert!(err
        .to_string()
        .contains("@open URL must begin with http:// or https://"));

    fs::remove_dir_all(dir).expect("cleanup");
}
