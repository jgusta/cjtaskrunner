#[test]
fn watch_blocks_reject_await() {
    let dir = temp_path("watch-await");
    fs::create_dir_all(&dir).expect("mkdir");
    write_taskfile(
        &dir,
        r#"root:
  @watch .
    @await child
child:
  @success
"#,
    );

    let stderr = assert_failure(&run_cj(&dir, &["root"]));
    assert!(stderr.contains("@await cannot be used inside @watch"));

    fs::remove_dir_all(dir).expect("cleanup");
}
