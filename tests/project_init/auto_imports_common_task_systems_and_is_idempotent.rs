#[test]
fn auto_imports_common_task_systems_and_is_idempotent() {
    let dir = temp_path("auto");
    fs::create_dir_all(&dir).expect("create project");
    fs::write(
        dir.join("package.json"),
        r#"{
  "packageManager": "pnpm@10.0.0",
  "scripts": {
    "build": "vite build",
    "lint:fix": "eslint --fix"
  }
}
"#,
    )
    .expect("write package.json");
    fs::write(
        dir.join("deno.json"),
        r#"{"tasks":{"build":"deno task build"}}
"#,
    )
    .expect("write deno.json");
    fs::write(
        dir.join("Makefile"),
        ".PHONY: build release\nVERSION := 1\nbuild:\n\ttrue\nrelease: build\n\ttrue\n",
    )
    .expect("write Makefile");
    fs::write(
        dir.join("Justfile"),
        "build:\n  cargo build\ndeploy target:\n  echo {{target}}\nvalue := 'x'\n",
    )
    .expect("write Justfile");

    let stdout = assert_success(&run_cj(&dir, &["--auto"]));
    assert!(stdout.contains("with 6 imported tasks"));
    let source = fs::read_to_string(dir.join("cjtasks")).expect("read generated cjtasks");
    assert!(source.starts_with("# Imported from package.json by cj --auto\n"));
    for expected in [
        "build:\n  @pragma from package.json:scripts.build\n  pnpm run build",
        "lint:\n  fix:\n    pnpm run lint:fix",
        "build2:\n  @pragma from deno.json:tasks.build\n  deno task build",
        "build3:\n  @pragma from Makefile:build\n  make build",
        "release:\n  @pragma from Makefile:release\n  make release",
        "build4:\n  @pragma from Justfile:build\n  just build",
    ] {
        assert!(
            source.contains(expected),
            "missing generated task: {expected}"
        );
    }
    assert!(!source.contains("deploy:"));
    assert!(!source.contains("PHONY:"));
    assert!(!source.contains("npm-build"));
    assert_success(&run_cj(&dir, &[]));

    let second = assert_success(&run_cj(&dir, &["--auto"]));
    assert!(second.contains("no new tasks to add"));
    assert_eq!(
        fs::read_to_string(dir.join("cjtasks")).expect("read unchanged cjtasks"),
        source
    );

    fs::remove_dir_all(dir).expect("remove project");
}
