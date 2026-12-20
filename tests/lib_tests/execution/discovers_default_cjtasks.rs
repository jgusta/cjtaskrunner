#[test]
fn discovers_default_cjtasks() {
    let dir = test_path("discover");
    fs::create_dir_all(&dir).expect("mkdir");
    File::create(dir.join("local.cjtasks")).expect("local.cjtasks");
    File::create(dir.join("cjtasks")).expect("cjtasks");

    let discovered = discover_task_file(&dir).expect("discover");
    assert_eq!(discovered.file_name().unwrap(), "cjtasks");

    fs::remove_dir_all(dir).expect("cleanup");
}
