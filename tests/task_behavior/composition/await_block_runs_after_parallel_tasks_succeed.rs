#[test]
fn await_block_runs_after_parallel_tasks_succeed() {
    let dir = temp_path("await-tasks");
    fs::create_dir_all(&dir).expect("mkdir");
    write_taskfile(
        &dir,
        r#"dev:
  client:
    @shell sleep 1 && printf client > client.txt
  server:
    @shell sleep 1 && printf server > server.txt
  @await dev:server dev:client
    @if-exists client.txt
      @if-exists server.txt
        @shell printf ready > ready.txt
"#,
    );
    let start = std::time::Instant::now();

    assert_success(&run_cj_with_env(&dir, &["dev"], &[("CJ_JOBS", "2")]));

    assert_eq!(
        fs::read_to_string(dir.join("ready.txt")).expect("ready"),
        "ready"
    );
    assert!(
        start.elapsed() < std::time::Duration::from_millis(1900),
        "awaited tasks should run in parallel"
    );

    fs::remove_dir_all(dir).expect("cleanup");
}
