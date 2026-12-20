#[test]
fn no_args_lists_discovered_tasks() {
    let dir = test_path("list-tasks");
    fs::create_dir_all(&dir).expect("mkdir");
    fs::write(
        dir.join("cjtasks"),
        "@help:\n  Root help.\nbuild:\n  @desc compile project\n  @help:\n    Build help.\n  true\n",
    )
    .expect("write cjtasks");

    let code = run_cli_from_cwd(&[], &dir).expect("list");
    assert_eq!(code, 0);

    fs::remove_dir_all(dir).expect("cleanup");
}
