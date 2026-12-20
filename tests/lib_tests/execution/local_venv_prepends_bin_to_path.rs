#[test]
fn local_venv_prepends_bin_to_path() {
    let dir = test_path("venv");
    fs::create_dir_all(dir.join(".venv/bin")).expect("mkdir");

    let mut effective = HashMap::from([("PATH".to_string(), "/usr/bin".to_string())]);
    apply_python_venv(&dir, &mut effective).expect("venv");

    let expected_prefix = dir.join(".venv/bin").to_string_lossy().to_string();
    assert_eq!(
        effective["VIRTUAL_ENV"],
        dir.join(".venv").to_string_lossy()
    );
    assert!(effective["PATH"].starts_with(&format!("{expected_prefix}:")));

    fs::remove_dir_all(dir).expect("cleanup");
}
