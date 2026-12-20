#[test]
fn canonical_base_is_displayed_when_overlays_exist() {
    let dir = temp_dir("base-selection");
    fs::write(dir.join("cjtasks"), "show:\n  @echo base\n").unwrap();
    fs::write(dir.join("local.cjtasks"), "show:\n  @echo local\n").unwrap();

    let listing = run_cj(&dir, &[]);
    let output = String::from_utf8_lossy(&listing.stdout);
    assert!(output.starts_with("Tasks in cjtasks:"));
    assert!(output.contains("show"));

    let run = run_cj(&dir, &["show"]);
    assert_eq!(String::from_utf8_lossy(&run.stdout).trim(), "local");
}
