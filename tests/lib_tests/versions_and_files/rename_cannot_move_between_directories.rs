#[test]
fn rename_cannot_move_between_directories() {
    let dir = test_path("rename-no-move");
    fs::create_dir_all(dir.join("other")).expect("mkdir");
    fs::write(dir.join("a.txt"), "a").expect("write a");
    let parsed = parse_task_file("run:\n  @rename a.txt other/a.txt\n", Path::new("cjtasks"))
        .expect("parse");
    let mut env = minimal_env();

    let err =
        run_task_from_dir(&dir, &parsed, "run", &mut env).expect_err("rename should not move");
    assert!(err.to_string().contains("cannot move across directories"));

    fs::remove_dir_all(dir).expect("cleanup");
}
