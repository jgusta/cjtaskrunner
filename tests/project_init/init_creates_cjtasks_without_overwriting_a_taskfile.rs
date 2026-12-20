#[test]
fn init_creates_cjtasks_without_overwriting_a_taskfile() {
    let dir = temp_path("init");
    fs::create_dir_all(&dir).expect("create project");

    let stdout = assert_success(&run_cj(&dir, &["--init"]));
    assert!(stdout.contains("created"));
    assert_eq!(
        fs::metadata(dir.join("cjtasks"))
            .expect("cjtasks metadata")
            .len(),
        0
    );

    assert_failure_contains(&run_cj(&dir, &["--init"]), "taskfile already exists");
    assert_eq!(
        fs::metadata(dir.join("cjtasks"))
            .expect("cjtasks metadata")
            .len(),
        0
    );

    fs::remove_dir_all(dir).expect("remove project");
}
