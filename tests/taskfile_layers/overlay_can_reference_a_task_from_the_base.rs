#[test]
fn overlay_can_reference_a_task_from_the_base() {
    let dir = temp_dir("layer-cross-reference");
    fs::write(dir.join("cjtasks"), "worker:\n  @echo worker\n").unwrap();
    fs::write(
        dir.join("development.cjtasks"),
        "dev:\n  @await worker\n    @echo complete\n",
    )
    .unwrap();

    let result = run_cj(&dir, &["dev"]);
    assert_eq!(result.status.code(), Some(0));
}
