#[test]
fn unescapes_literal_variable_markers() {
    assert_eq!(
        unescape_variable_literals(r"Literal \$NAME and \${NAME}"),
        "Literal $NAME and ${NAME}"
    );
}
