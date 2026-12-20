#[test]
fn task_listing_uses_taskfile_path_relative_to_invocation_directory() {
    let dir = temp_path("relative-taskfile-heading");
    fs::create_dir_all(&dir).expect("mkdir");
    fs::write(dir.join("local.cjtasks"), "build:\n  true\n").expect("write taskfile");

    let stdout = assert_success(&run_cj(&dir, &[]));
    assert!(stdout.starts_with("Tasks in local.cjtasks:"));
    assert!(!stdout.contains(&dir.display().to_string()));

    fs::remove_dir_all(dir).expect("cleanup");
}
