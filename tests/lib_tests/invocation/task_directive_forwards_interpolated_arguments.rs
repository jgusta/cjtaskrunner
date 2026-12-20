#[test]
fn task_directive_forwards_interpolated_arguments() {
    let dir = test_path("task-directive-arguments");
    fs::create_dir_all(&dir).expect("mkdir");
    let parsed = parse_task_file(
        r#"parent:
  @set DESTINATION production
  @task child $DESTINATION "release tag"

child (TARGET, TAG):
  @shell printf '%s|%s' $TARGET $TAG > forwarded.txt
"#,
        Path::new("cjtasks"),
    )
    .expect("parse");
    let mut env = minimal_env();

    let code = run_task_from_dir(&dir, &parsed, "parent", &mut env).expect("run parent");

    assert_eq!(code, 0);
    assert_eq!(
        fs::read_to_string(dir.join("forwarded.txt")).expect("forwarded output"),
        "production|release tag"
    );
    fs::remove_dir_all(dir).expect("cleanup");
}
