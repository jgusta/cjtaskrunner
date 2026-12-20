#[test]
fn base_bump_updates_the_base_when_overlays_are_loaded() {
    let dir = temp_dir("layer-base-bump");
    fs::write(
        dir.join("cjtasks"),
        "@version cli 1.0.0\nrelease:\n  @patch cli\n",
    )
    .unwrap();
    fs::write(dir.join("local.cjtasks"), "local:\n  @success\n").unwrap();

    let result = run_cj(&dir, &["release"]);
    assert_eq!(result.status.code(), Some(0));
    assert!(fs::read_to_string(dir.join("cjtasks"))
        .unwrap()
        .contains("@version cli 1.0.1"));
}
