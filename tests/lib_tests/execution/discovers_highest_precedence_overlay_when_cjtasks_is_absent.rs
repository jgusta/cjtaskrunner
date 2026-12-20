#[test]
fn discovers_highest_precedence_overlay_when_cjtasks_is_absent() {
    let dir = test_path("overlay-discover");
    fs::create_dir_all(&dir).expect("mkdir");
    File::create(dir.join("ignored.cjtasks")).expect("ignored.cjtasks");
    File::create(dir.join("production.cjtasks")).expect("production.cjtasks");
    File::create(dir.join("development.cjtasks")).expect("development.cjtasks");
    File::create(dir.join("local.cjtasks")).expect("local.cjtasks");

    let discovered = discover_task_file(&dir).expect("discover overlay");
    assert_eq!(discovered.file_name().unwrap(), "local.cjtasks");

    fs::remove_file(dir.join("local.cjtasks")).expect("remove local.cjtasks");
    fs::remove_file(dir.join("development.cjtasks")).expect("remove development.cjtasks");
    fs::remove_file(dir.join("production.cjtasks")).expect("remove production.cjtasks");
    let err = discover_task_file(&dir).expect_err("ignore arbitrary .cjtasks files");
    assert!(err.to_string().contains("no recognized taskfile found"));

    fs::remove_dir_all(dir).expect("cleanup");
}
