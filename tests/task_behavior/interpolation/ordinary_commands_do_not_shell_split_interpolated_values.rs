#[test]
fn ordinary_commands_do_not_shell_split_interpolated_values() {
    let dir = temp_path("direct");
    fs::create_dir_all(&dir).expect("mkdir");
    write_taskfile(
        &dir,
        "@env:\n  CJTEST_VALUE: a b; echo injected\nrun:\n  sh -c 'test \"$1\" = \"a b; echo injected\"' ignored $CJTEST_VALUE\n",
    );

    assert_success(&run_cj(&dir, &["run"]));

    fs::remove_dir_all(dir).expect("cleanup");
}
