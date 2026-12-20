#[test]
fn install_reports_invalid_paths_with_context() {
    let dir = test_path("install-errors");
    fs::create_dir_all(dir.join("tree")).expect("create directory source");
    fs::write(dir.join("program"), "program").expect("create file source");

    for (args, expected) in [
        ("program/ output", "Remove the trailing slash"),
        ("program program", "must be a directory"),
        ("tree tree/child", "inside the source directory"),
        ("missing output", "Check that the source exists"),
        ("program", "expects a source and a destination directory"),
    ] {
        let source = format!("run:\n  @install {args}\n");
        let parsed = parse_task_file(&source, Path::new("cjtasks")).expect("parse install task");
        let err = run_task_from_dir(&dir, &parsed, "run", &mut minimal_env()).unwrap_err();
        assert!(err.to_string().contains(expected), "{err}");
    }

    assert!(!dir.join("tree/child").exists());
    fs::remove_dir_all(dir).expect("cleanup");
}
