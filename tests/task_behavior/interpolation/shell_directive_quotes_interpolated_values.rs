#[test]
fn shell_directive_quotes_interpolated_values() {
    let dir = temp_path("shell");
    fs::create_dir_all(&dir).expect("mkdir");
    write_taskfile(
        &dir,
        "@env:\n  CJTEST_VALUE: safe; echo bad\nrun:\n  @shell printf '%s' $CJTEST_VALUE > out.txt\n",
    );

    assert_success(&run_cj(&dir, &["run"]));
    assert_eq!(
        fs::read_to_string(dir.join("out.txt")).expect("out"),
        "safe; echo bad"
    );

    fs::remove_dir_all(dir).expect("cleanup");
}
