#[test]
fn rejects_unrecognized_taskfile_name() {
    let dir = test_path("unrecognized-taskfile");
    fs::create_dir_all(&dir).expect("mkdir");
    fs::write(dir.join("unknown.cjtasks"), "run:\n  true\n").expect("write unknown.cjtasks");
    fs::write(dir.join("other-tasks"), "run:\n  true\n").expect("write other-tasks");

    resolve_invocation_from(
        &[
            dir.join("unknown.cjtasks").to_string_lossy().to_string(),
            "run".to_string(),
        ],
        &dir,
    )
    .expect_err("unrecognized taskfile name should fail");

    resolve_invocation_from(
        &[
            dir.join("other-tasks").to_string_lossy().to_string(),
            "run".to_string(),
        ],
        &dir,
    )
    .expect_err("unrecognized taskfile name should fail");

    fs::remove_dir_all(dir).expect("cleanup");
}
