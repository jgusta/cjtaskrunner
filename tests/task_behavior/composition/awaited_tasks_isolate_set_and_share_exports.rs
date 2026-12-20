#[test]
fn awaited_tasks_isolate_set_and_share_exports() {
    let dir = temp_path("await-mutation");
    fs::create_dir_all(&dir).expect("mkdir");
    write_taskfile(
        &dir,
        r#"root:
  @set PORT root
  @await setup expose
  @shell printf "$PORT:$EXPORTED" > out.txt
setup:
  @set PORT 3000
expose:
  @export EXPORTED yes
"#,
    );

    assert_success(&run_cj(&dir, &["root"]));
    assert_eq!(
        fs::read_to_string(dir.join("out.txt")).expect("out"),
        "root:yes"
    );

    fs::remove_dir_all(dir).expect("cleanup");
}
