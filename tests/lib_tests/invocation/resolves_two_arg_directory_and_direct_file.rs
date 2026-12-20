#[test]
fn resolves_two_arg_directory_and_direct_file() {
    let dir = test_path("two-arg");
    fs::create_dir_all(&dir).expect("mkdir");
    fs::write(dir.join("cjtasks"), "run:\n  true\n").expect("write cjtasks");

    let from_dir = resolve_invocation_from(
        &[dir.to_string_lossy().to_string(), "run".to_string()],
        &dir,
    )
    .expect("resolve dir");
    assert_eq!(
        from_dir,
        Invocation::Run {
            task_file: dir.join("cjtasks"),
            task_name: "run".to_string(),
            arguments: Vec::new(),
        }
    );

    let from_file = resolve_invocation_from(
        &[
            dir.join("cjtasks").to_string_lossy().to_string(),
            "run".to_string(),
        ],
        &dir,
    )
    .expect("resolve file");
    assert_eq!(
        from_file,
        Invocation::Run {
            task_file: dir.join("cjtasks"),
            task_name: "run".to_string(),
            arguments: Vec::new(),
        }
    );

    fs::remove_dir_all(dir).expect("cleanup");
}
