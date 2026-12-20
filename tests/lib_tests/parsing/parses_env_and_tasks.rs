#[test]
fn parses_env_and_tasks() {
    let path = Path::new("cjtasks");
    let parsed = parse_task_file(
        r#"
# Project tasks
@env:
  NODE_ENV: development
  PORT?: 5173
  EMPTY:

dev:
  @desc start development server
  echo # retained

test123:
  cargo test

build:dev:
  @desc build dev
  @help:
    Build dev artifacts.

    Use during local work.
  cargo build
"#,
        path,
    )
    .expect("parse");

    assert_eq!(parsed.env.overrides["NODE_ENV"], "development");
    assert_eq!(parsed.env.overrides["EMPTY"], "");
    assert_eq!(parsed.env.fallbacks["PORT"], "5173");
    assert_eq!(parsed.task_order, vec!["dev", "test123", "build:dev"]);
    assert_eq!(parsed.descriptions["dev"], "start development server");
    assert_eq!(parsed.descriptions["build:dev"], "build dev");
    assert_eq!(
        parsed.task_help["build:dev"],
        "Build dev artifacts.\n\nUse during local work."
    );
    assert_eq!(parsed.tasks["dev"][0].text, "echo # retained");
    assert_eq!(parsed.tasks["test123"][0].text, "cargo test");
    assert_eq!(parsed.tasks["build:dev"][0].text, "cargo build");
}
