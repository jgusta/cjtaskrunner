#[test]
fn selected_venv_requires_bin_directory() {
    let dir = test_path("bad-venv");
    fs::create_dir_all(dir.join(".venv")).expect("mkdir");

    let mut effective = HashMap::new();
    let err = apply_python_venv(&dir, &mut effective).expect_err("missing bin");

    assert!(err.to_string().contains(".venv/bin"));
    fs::remove_dir_all(dir).expect("cleanup");
}
