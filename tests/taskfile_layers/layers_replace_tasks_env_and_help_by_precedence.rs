#[test]
fn layers_replace_tasks_env_and_help_by_precedence() {
    let dir = temp_dir("layers-precedence");
    fs::write(
        dir.join("cjtasks"),
        "@env:\n  VALUE: base\n@help:\n  base help\nshow (ARG):\n  @echo base-$VALUE-$ARG\n",
    )
    .unwrap();
    fs::write(
        dir.join("production.cjtasks"),
        "@env:\n  VALUE?: production\nshow (NAME):\n  @echo production-$VALUE-$NAME\n",
    )
    .unwrap();
    fs::write(
        dir.join("local.cjtasks"),
        "@env:\n  VALUE: local\n@help:\n  local help\nshow (ITEM):\n  @echo local-$VALUE-$ITEM\n",
    )
    .unwrap();

    let run = run_cj(&dir, &["show", "value"]);
    assert_eq!(run.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(&run.stdout).trim(),
        "local-local-value"
    );

    let help = run_cj(&dir, &["help"]);
    assert!(String::from_utf8_lossy(&help.stdout).contains("local help"));
}
