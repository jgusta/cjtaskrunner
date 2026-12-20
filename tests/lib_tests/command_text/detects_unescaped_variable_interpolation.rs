#[test]
fn detects_unescaped_variable_interpolation() {
    for input in [
        "$NAME",
        "${NAME}",
        "${NAME?fallback}",
        "prefix $NAME suffix",
        "prefix ${NAME} suffix",
    ] {
        assert!(contains_variable_interpolation(input), "{input}");
    }

    for input in ["$", "$5", r"\$NAME", r"\${NAME}", "plain text"] {
        assert!(!contains_variable_interpolation(input), "{input}");
    }
}
