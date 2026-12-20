#[test]
fn bare_relative_task_file_runs_from_current_directory() {
    let dir = test_path("relative-file");
    fs::create_dir_all(&dir).expect("mkdir");
    fs::write(dir.join("cjtasks"), "run:\n  @shell pwd > out.txt\n").expect("write cjtasks");

    let code = run_cli_from_cwd(&["cjtasks".to_string(), "run".to_string()], &dir).expect("run");
    assert_eq!(code, 0);
    let reported = fs::read_to_string(dir.join("out.txt")).expect("out");
    assert_eq!(
        fs::canonicalize(reported.trim()).expect("reported pwd"),
        fs::canonicalize(&dir).expect("dir")
    );

    fs::remove_dir_all(dir).expect("cleanup");
}
