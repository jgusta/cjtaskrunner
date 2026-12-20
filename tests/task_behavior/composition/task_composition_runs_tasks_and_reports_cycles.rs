#[test]
fn task_composition_runs_tasks_and_reports_cycles() {
    let dir = temp_path("task");
    fs::create_dir_all(&dir).expect("mkdir");
    write_taskfile(
        &dir,
        "first:\n  @task second\nsecond:\n  true\ncycle:\n  @task cycle\n",
    );

    assert_success(&run_cj(&dir, &["first"]));
    let stderr = assert_failure(&run_cj(&dir, &["cycle"]));
    assert!(stderr.contains("recursive @task cycle"));

    fs::remove_dir_all(dir).expect("cleanup");
}
