#[test]
fn variable_interpolation_distinguishes_absent_empty_and_present_values() {
    use crate::command_text::interpolate_text;
    use crate::runtime::QuoteMode;
    use std::collections::HashMap;

    for input in ["$NAME", "${NAME}", "${NAME?}", "${NAME?fallback}"] {
        for value in ["", "current value"] {
            let vars = HashMap::from([("NAME".to_string(), value.to_string())]);
            assert_eq!(
                interpolate_text(input, &vars, QuoteMode::None).unwrap(),
                value,
                "{input}"
            );
        }
    }

    let vars = HashMap::new();
    for input in ["$NAME", "${NAME}"] {
        for mode in [QuoteMode::None, QuoteMode::Shell] {
            let error = interpolate_text(input, &vars, mode).unwrap_err();
            assert_eq!(error.to_string(), "missing variable: NAME");
        }
    }
    for (input, expected) in [
        ("${NAME?}", ""),
        ("${NAME?fallback}", "fallback"),
        ("${NAME?\"fallback value\"}", "fallback value"),
    ] {
        assert_eq!(
            interpolate_text(input, &vars, QuoteMode::None).unwrap(),
            expected
        );
    }
    assert_eq!(
        interpolate_text("${NAME?}", &vars, QuoteMode::Shell).unwrap(),
        "''"
    );
}
