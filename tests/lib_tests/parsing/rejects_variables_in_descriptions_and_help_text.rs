#[test]
fn rejects_variables_in_descriptions_and_help_text() {
    for (source, expected_line, expected_context) in [
        (
            "run:\n  @desc deploy $TARGET\n  true\n",
            "cjtasks:2",
            "@desc text cannot contain variables",
        ),
        (
            "@help:\n  Home is ${HOME}\nrun:\n  true\n",
            "cjtasks:2",
            "@help: text cannot contain variables",
        ),
        (
            "run:\n  @help:\n    Missing: ${NAME?fallback}\n  true\n",
            "cjtasks:3",
            "@help: text cannot contain variables",
        ),
    ] {
        let err = parse_task_file(source, Path::new("cjtasks"))
            .expect_err("metadata variables should fail");
        let message = err.to_string();
        assert!(message.contains(expected_line), "{message}");
        assert!(message.contains(expected_context), "{message}");
    }

    let parsed = parse_task_file(
        "@help:\n  Literal \\$HOME\nrun:\n  @desc Literal \\${NAME}\n  true\n",
        Path::new("cjtasks"),
    )
    .expect("escaped dollars are literal metadata text");
    assert_eq!(parsed.help.as_deref(), Some("Literal $HOME"));
    assert_eq!(parsed.descriptions["run"], "Literal ${NAME}");
}
