#[test]
fn conditionals_switches_and_runtime_env_mutations_work_together() {
    let dir = temp_path("controls");
    fs::create_dir_all(&dir).expect("mkdir");
    fs::write(dir.join("exists.txt"), "").expect("exists");
    write_taskfile(
        &dir,
        r#"run:
  @set MODE prod
  @if $MODE == prod
    @shell printf yes > if.txt
  @else
    @shell printf no > if.txt
  @if-exists exists.txt
    @export FOUND 1
  @set FOUND_NAME FOUND
  @if-set $FOUND_NAME
    @shell printf found > found.txt
  @switch $MODE
    @case dev
      @shell printf dev > switch.txt
    @case prod
      @shell printf prod > switch.txt
    @default
      @shell printf default > switch.txt
  @unset $FOUND_NAME
  @if-not-set $FOUND_NAME
    @shell printf unset > unset.txt
"#,
    );

    assert_success(&run_cj(&dir, &["run"]));

    assert_eq!(fs::read_to_string(dir.join("if.txt")).expect("if"), "yes");
    assert_eq!(
        fs::read_to_string(dir.join("found.txt")).expect("found"),
        "found"
    );
    assert_eq!(
        fs::read_to_string(dir.join("switch.txt")).expect("switch"),
        "prod"
    );
    assert_eq!(
        fs::read_to_string(dir.join("unset.txt")).expect("unset"),
        "unset"
    );

    fs::remove_dir_all(dir).expect("cleanup");
}
