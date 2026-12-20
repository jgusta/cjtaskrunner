#[test]
fn default_task_runs_by_name() {
    let dir = test_path("default-flag");
    fs::create_dir_all(&dir).expect("mkdir");
    fs::write(
        dir.join("cjtasks"),
        "default:\n  @shell printf ok > default.txt\n",
    )
    .expect("write cjtasks");

    let code = run_cli_from_cwd(&["default".to_string()], &dir).expect("default");
    assert_eq!(code, 0);
    assert_eq!(
        fs::read_to_string(dir.join("default.txt")).expect("read"),
        "ok"
    );

    fs::remove_dir_all(dir).expect("cleanup");
}
