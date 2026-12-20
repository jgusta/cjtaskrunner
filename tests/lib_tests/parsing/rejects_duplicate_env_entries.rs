#[test]
fn rejects_duplicate_env_entries() {
    let err = parse_task_file(
        "@env:\n  NAME: one\n  NAME?: two\nrun:\n  echo hi\n",
        Path::new("cjtasks"),
    )
    .expect_err("duplicate env should fail");

    assert!(err.to_string().contains("duplicate env entry 'NAME'"));
}
