#[test]
fn run_flag_executes_one_line_task_without_taskfile() {
    let dir = temp_path("run-line");
    fs::create_dir_all(&dir).expect("mkdir");

    assert_success(&run_cj(
        &dir,
        &["--run", "@shell printf run-line > out.txt"],
    ));
    assert_eq!(
        fs::read_to_string(dir.join("out.txt")).expect("out"),
        "run-line"
    );

    fs::remove_dir_all(dir).expect("cleanup");
}
