#[test]
fn format_flag_formats_discovered_taskfile() {
    let dir = test_path("format-flag");
    fs::create_dir_all(&dir).expect("mkdir");
    fs::write(dir.join("cjtasks"), "run:\t\n\ttrue\t\n").expect("write cjtasks");

    let code = run_cli_from_cwd(&["--format".to_string()], &dir).expect("format");
    assert_eq!(code, 0);
    assert_eq!(
        fs::read_to_string(dir.join("cjtasks")).expect("read"),
        "run:\n  true\n"
    );

    fs::remove_dir_all(dir).expect("cleanup");
}
