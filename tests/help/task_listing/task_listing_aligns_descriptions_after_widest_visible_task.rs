#[test]
fn task_listing_aligns_descriptions_after_widest_visible_task() {
    let dir = temp_path("aligned-summary-descriptions");
    fs::create_dir_all(&dir).expect("mkdir");
    fs::write(
        dir.join("cjtasks"),
        r#"a:
  @desc short task
  true

longer-task (TARGET):
  @desc longer task
  @help:
    More help.
  true
"#,
    )
    .expect("write taskfile");

    let summary = assert_success(&run_cj(&dir, &[]));
    let short = summary
        .lines()
        .find(|line| line.contains("short task"))
        .expect("short description row");
    let long = summary
        .lines()
        .find(|line| line.contains("longer task"))
        .expect("long description row");
    assert_eq!(
        short.find("short task"),
        long.find("longer task"),
        "summary descriptions should share one column\n{summary}"
    );
    assert!(
        long.contains("longer-task ($TARGET)  longer task"),
        "summary descriptions should start at least two spaces after the widest task label\n{summary}"
    );

    fs::remove_dir_all(dir).expect("cleanup");
}
