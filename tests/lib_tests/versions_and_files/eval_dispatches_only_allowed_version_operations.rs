#[test]
fn eval_dispatches_only_allowed_version_operations() {
    let dir = test_path("eval");
    fs::create_dir_all(&dir).expect("create fixture");
    let taskfile = dir.join("cjtasks");

    for (operation, initial, expected) in [
        ("patch", "1.2.3", "1.2.4"),
        ("minor", "1.2.3", "1.3.0"),
        ("major", "1.2.3", "2.0.0"),
        ("release", "1.2.3-rc.1", "1.2.3"),
    ] {
        fs::write(
            &taskfile,
            format!("@version app {initial}\nbump (OP, NAME):\n  @eval $OP $NAME\n"),
        )
        .expect("write taskfile");
        let args = ["bump", operation, "app"].map(str::to_owned);
        assert_eq!(run_cli_from_cwd(&args, &dir).expect("evaluate bump"), 0);
        assert!(fs::read_to_string(&taskfile)
            .unwrap()
            .starts_with(&format!("@version app {expected}\n")));
    }

    fs::write(
        &taskfile,
        "@version app 1.2.3\nbump (OP, LABEL):\n  @eval $OP app $LABEL\n",
    )
    .expect("write prerelease taskfile");
    let args = ["bump", "pre", "beta.2"].map(str::to_owned);
    assert_eq!(
        run_cli_from_cwd(&args, &dir).expect("evaluate prerelease"),
        0
    );
    assert!(fs::read_to_string(&taskfile)
        .unwrap()
        .starts_with("@version app 1.2.3-beta.2\n"));

    let source = "@version app 1.2.3\nbump (OP):\n  @eval $OP app\n";
    fs::write(&taskfile, source).expect("reset taskfile");
    for operation in ["shell", "eval", "@patch", "patch app"] {
        let args = ["bump", operation].map(str::to_owned);
        let error = run_cli_from_cwd(&args, &dir).expect_err("reject unsupported operation");
        assert!(error.to_string().contains("@eval cannot run"), "{error}");
        assert_eq!(fs::read_to_string(&taskfile).unwrap(), source);
    }

    let source = "@version app 1.2.3\nrun:\n  @await worker\nworker:\n  @eval patch app\n";
    fs::write(&taskfile, source).expect("write await fixture");
    let error = run_cli_from_cwd(&["run".into()], &dir).expect_err("reject eval in awaited task");
    assert!(error.to_string().contains("cannot use @eval"), "{error}");
    assert_eq!(fs::read_to_string(&taskfile).unwrap(), source);
    fs::remove_dir_all(dir).expect("cleanup");
}
