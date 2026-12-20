#[test]
fn await_failure_skips_success_block_and_can_be_handled_by_or() {
    let dir = temp_path("await-or");
    fs::create_dir_all(&dir).expect("mkdir");
    write_taskfile(
        &dir,
        r#"root:
  @await failer
    @shell printf bad > should-not-exist.txt
  @or
    @shell printf failed > failed.txt
failer:
  @fail
"#,
    );

    assert_success(&run_cj(&dir, &["root"]));

    assert!(!dir.join("should-not-exist.txt").exists());
    assert_eq!(
        fs::read_to_string(dir.join("failed.txt")).expect("failed"),
        "failed"
    );

    fs::remove_dir_all(dir).expect("cleanup");
}
