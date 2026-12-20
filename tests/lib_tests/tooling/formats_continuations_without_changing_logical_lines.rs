#[test]
fn formats_continuations_without_changing_logical_lines() {
    let source = "run:\r\n  echo dist/\\\r\n\ttool \\\r\n--flag\r\n  echo done\r\n";
    let formatted = format_taskfile_source(source);
    assert_eq!(
        formatted,
        "run:\n  echo dist/\\\n    tool \\\n    --flag\n  echo done\n"
    );
    let path = Path::new("cjtasks");
    let parsed = parse_task_file(source, path).expect("parse unformatted continuation");
    assert_eq!(parsed.tasks["run"][0].text, "echo dist/tool --flag");
    assert_eq!(parsed.tasks["run"][1].line_number, 5);
    assert_eq!(
        parse_task_file(&formatted, path).expect("parse formatted continuation"),
        parsed
    );
    assert_eq!(format_taskfile_source(&formatted), formatted);

    for source in ["run:\n  echo hi \\ \n  echo done\n", "run:\n  echo hi \\"] {
        assert_eq!(format_taskfile_source(source), source);
    }
}
