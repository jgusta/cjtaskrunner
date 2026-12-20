#[test]
fn rejects_bad_indentation() {
    let err = parse_task_file("run:\n   echo hi\n", Path::new("cjtasks"))
        .expect_err("bad indentation should fail");

    assert!(err.to_string().contains("indentation levels"));
}
