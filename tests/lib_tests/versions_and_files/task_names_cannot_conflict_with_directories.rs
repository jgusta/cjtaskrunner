#[test]
fn task_names_cannot_conflict_with_directories() {
    let dir = test_path("task-dir-conflict");
    fs::create_dir_all(dir.join("build")).expect("mkdir build");
    fs::write(dir.join("cjtasks"), "build:\n  true\n").expect("write cjtasks");

    let err = run_cli_from_cwd(&[], &dir).expect_err("task/folder conflict should fail");
    assert!(err
        .to_string()
        .contains("task name conflicts with directory"));

    fs::remove_dir_all(dir).expect("cleanup");
}
