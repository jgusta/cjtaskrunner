#[test]
fn semicolons_open_inline_block_bodies() {
    let path = Path::new("cjtasks");
    let parsed = parse_task_file(
        "nested:\n  @task pass; @and; @task pass; @and; @task pass\n\
         siblings:\n  @task pass\n  @and; @task pass\n  @and; @task pass\n\
         failure:\n  @task fail\n  @and; @task pass\n  @and; @task pass\n\
         recover:\n  @task fail; @or; @task pass\n\
         spacing:\n  @and;  @success\n  @and;@success\n  @and; true\n  @and;\t@success\n\
         pass:\n  @success\nfail:\n  @fail\n",
        path,
    )
    .expect("parse inline blocks");

    for (name, expected) in [
        ("nested", &[2, 2, 4, 4, 6][..]),
        ("siblings", &[2, 2, 4, 2, 4]),
        ("spacing", &[2, 4, 2, 2, 2, 2, 2, 2]),
    ] {
        let actual: Vec<_> = parsed.tasks[name].iter().map(|line| line.indent).collect();
        assert_eq!(actual, expected);
    }

    for (name, expected) in [
        ("nested", 0),
        ("siblings", 0),
        ("failure", 1),
        ("recover", 0),
    ] {
        assert_eq!(
            run_task_from_dir(Path::new("."), &parsed, name, &mut minimal_env()).expect("run task"),
            expected,
            "{name}"
        );
    }
}
