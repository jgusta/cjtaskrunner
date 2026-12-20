#[test]
fn clean_cannot_remove_scope_base_or_parent_directories() {
    let dir = test_path("clean-scope-base");
    fs::create_dir_all(dir.join("child/grandchild")).expect("mkdir");
    fs::write(dir.join("child/grandchild/stale.txt"), "stale").expect("stale");

    let parsed = parse_task_file(
        r#"clean-child:
  @clean child/grandchild/stale.txt
clean-scope:
  @clean .
clean-parent:
  @cd child
  @if true
    @clean ..
"#,
        Path::new("cjtasks"),
    )
    .expect("parse");

    let mut env = minimal_env();
    let code = run_task_from_dir(&dir, &parsed, "clean-child", &mut env).expect("clean child");
    assert_eq!(code, 0);
    assert!(!dir.join("child/grandchild/stale.txt").exists());

    let mut env = minimal_env();
    let err = run_task_from_dir(&dir, &parsed, "clean-scope", &mut env)
        .expect_err("cleaning scope base should fail");
    assert!(err
        .to_string()
        .contains("@clean cannot remove the current scope directory or any parent directory"));
    assert!(dir.is_dir());

    let mut env = minimal_env();
    let err = run_task_from_dir(&dir, &parsed, "clean-parent", &mut env)
        .expect_err("cleaning parent should fail");
    assert!(err
        .to_string()
        .contains("@clean cannot remove the current scope directory or any parent directory"));
    assert!(dir.join("child").is_dir());

    fs::remove_dir_all(dir).expect("cleanup");
}
