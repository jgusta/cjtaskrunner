#[test]
fn resolves_single_arg_from_current_directory() {
    let dir = test_path("single-arg");
    fs::create_dir_all(&dir).expect("mkdir");
    fs::write(dir.join("cjtasks"), "run:\n  true\n").expect("write cjtasks");

    let resolved = resolve_invocation_from(&["run".to_string()], &dir).expect("resolve");
    assert_eq!(
        resolved,
        Invocation::Run {
            task_file: dir.join("cjtasks"),
            task_name: "run".to_string(),
            arguments: Vec::new(),
        }
    );

    let listed = resolve_invocation_from(&[], &dir).expect("resolve list");
    assert_eq!(
        listed,
        Invocation::List {
            task_file: dir.join("cjtasks")
        }
    );

    fs::remove_dir_all(dir).expect("cleanup");
}
