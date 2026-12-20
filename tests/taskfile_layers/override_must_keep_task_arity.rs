#[test]
fn override_must_keep_task_arity() {
    let dir = temp_dir("layer-arity");
    fs::write(dir.join("cjtasks"), "build (TARGET):\n  @success\n").unwrap();
    fs::write(dir.join("local.cjtasks"), "build:\n  @success\n").unwrap();

    let result = run_cj(&dir, &[]);
    assert_ne!(result.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&result.stderr).contains("overrides arity 1 with arity 0"));
}
