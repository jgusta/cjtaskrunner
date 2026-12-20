#[test]
#[cfg(unix)]
fn addpath_prepends_and_exports_from_a_called_task() {
    use std::os::unix::fs::PermissionsExt;

    let dir = test_path("addpath");
    let old = dir.join("old");
    let selected = dir.join("tools/bin with spaces");
    fs::create_dir_all(&old).expect("create original bin");
    fs::create_dir_all(&selected).expect("create prepended bin");
    for (folder, result) in [(&old, "old"), (&selected, "prepended")] {
        let command = folder.join("select-tool");
        fs::write(
            &command,
            format!("#!/bin/sh\nprintf '%s' {result} > selected\n"),
        )
        .unwrap();
        fs::set_permissions(command, fs::Permissions::from_mode(0o755)).unwrap();
    }

    let source = r#"run:
  @task setup
  select-tool
setup:
  @cd tools
  @addpath "bin with spaces"
"#;
    let parsed = parse_task_file(source, Path::new("cjtasks")).expect("parse task");
    let mut env = RuntimeEnv::new(HashMap::from([(
        "PATH".into(),
        old.to_str().unwrap().into(),
    )]));
    assert_eq!(
        run_task_from_dir(&dir, &parsed, "run", &mut env).unwrap(),
        0
    );
    assert_eq!(
        fs::read_to_string(dir.join("selected")).unwrap(),
        "prepended"
    );
    assert_eq!(
        std::env::split_paths(&env.vars["PATH"]).collect::<Vec<_>>(),
        [selected, old]
    );
    fs::remove_dir_all(dir).expect("cleanup");
}
