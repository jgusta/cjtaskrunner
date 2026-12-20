#[test]
fn set_capture_blocks_capture_stdout_without_leaking_nested_output() {
    let dir = temp_path("set-capture");
    fs::create_dir_all(&dir).expect("mkdir");
    write_taskfile(
        &dir,
        r#"run:
  @set OUT:
    @echo before
    @set INNER:
      @echo inner
    @echo after
  @shell printf %s $OUT > out.txt
  @shell printf %s $INNER > inner.txt
"#,
    );

    assert_success(&run_cj(&dir, &["run"]));
    assert_eq!(
        fs::read_to_string(dir.join("out.txt")).expect("out"),
        "before\nafter"
    );
    assert_eq!(
        fs::read_to_string(dir.join("inner.txt")).expect("inner"),
        "inner"
    );

    fs::remove_dir_all(dir).expect("cleanup");
}
