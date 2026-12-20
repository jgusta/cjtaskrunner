#[test]
fn interpolation_requires_variables_unless_a_fallback_is_given() {
    let dir = temp_path("braced-vars");
    fs::create_dir_all(&dir).expect("mkdir");
    write_taskfile(
        &dir,
        r#"@env:
  EMPTY:
run:
  @shell printf '%s|%s|%s|%s|%s' ${MISSING?} ${EMPTY} ${MISSING?fallback} ${MISSING?"quoted fallback"} ${EMPTY?} > out.txt
required:
  @echo ${MISSING}
required-unbraced:
  @echo $MISSING
invalid-interpolation:
  @echo ${1BAD}
"#,
    );

    assert_success(&run_cj(&dir, &["run"]));
    assert_eq!(
        fs::read_to_string(dir.join("out.txt")).expect("out"),
        "||fallback|quoted fallback|"
    );

    for task in ["required", "required-unbraced"] {
        let stderr = assert_failure(&run_cj(&dir, &[task]));
        assert!(stderr.contains("missing variable: MISSING"));
    }

    let stderr = assert_failure(&run_cj(&dir, &["invalid-interpolation"]));
    assert!(stderr.contains("invalid variable interpolation"));

    fs::remove_dir_all(dir).expect("cleanup");
}
