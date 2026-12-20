#[test]
fn set_is_internal_until_exported() {
    let dir = test_path("export");
    fs::create_dir_all(&dir).expect("mkdir");
    let parsed = parse_task_file(
        r#"run:
  @set SECRET hidden
  @shell printf "\${SECRET:-missing}" > before.txt
  @export SECRET
  @shell printf "\$SECRET" > after.txt
"#,
        Path::new("cjtasks"),
    )
    .expect("parse");
    let mut env = minimal_env();

    let code = run_task_from_dir(&dir, &parsed, "run", &mut env).expect("run");
    assert_eq!(code, 0);
    assert_eq!(
        fs::read_to_string(dir.join("before.txt")).expect("before"),
        "missing"
    );
    assert_eq!(
        fs::read_to_string(dir.join("after.txt")).expect("after"),
        "hidden"
    );

    fs::remove_dir_all(dir).expect("cleanup");
}
