#[test]
fn cd_and_back_manage_scoped_working_directories() {
    let dir = test_path("cd");
    fs::create_dir_all(dir.join("sub/child")).expect("mkdir");
    let parsed = parse_task_file(
        r#"run:
  @shell pwd > root.txt
  @cd sub
  @shell pwd > sub.txt
  @if true
    @cd child
    @shell pwd > child.txt
  @shell pwd > after-block.txt
  @back
  @shell pwd > after-back.txt
  @back
  @shell pwd > after-extra-back.txt
"#,
        Path::new("cjtasks"),
    )
    .expect("parse");
    let mut env = minimal_env();

    let code = run_task_from_dir(&dir, &parsed, "run", &mut env).expect("run");
    assert_eq!(code, 0);

    let canonical_dir = fs::canonicalize(&dir).expect("dir");
    let canonical_sub = fs::canonicalize(dir.join("sub")).expect("sub");
    let canonical_child = fs::canonicalize(dir.join("sub/child")).expect("child");

    assert_eq!(
        fs::canonicalize(
            fs::read_to_string(dir.join("root.txt"))
                .expect("root")
                .trim()
        )
        .expect("root pwd"),
        canonical_dir
    );
    assert_eq!(
        fs::canonicalize(
            fs::read_to_string(dir.join("sub/sub.txt"))
                .expect("sub")
                .trim()
        )
        .expect("sub pwd"),
        canonical_sub
    );
    assert_eq!(
        fs::canonicalize(
            fs::read_to_string(dir.join("sub/child/child.txt"))
                .expect("child")
                .trim()
        )
        .expect("child pwd"),
        canonical_child
    );
    assert_eq!(
        fs::canonicalize(
            fs::read_to_string(dir.join("sub/after-block.txt"))
                .expect("after block")
                .trim()
        )
        .expect("after block pwd"),
        canonical_sub
    );
    assert_eq!(
        fs::canonicalize(
            fs::read_to_string(dir.join("after-back.txt"))
                .expect("after back")
                .trim()
        )
        .expect("after back pwd"),
        canonical_dir
    );
    assert_eq!(
        fs::canonicalize(
            fs::read_to_string(dir.join("after-extra-back.txt"))
                .expect("after extra back")
                .trim()
        )
        .expect("after extra back pwd"),
        canonical_dir
    );

    fs::remove_dir_all(dir).expect("cleanup");
}
