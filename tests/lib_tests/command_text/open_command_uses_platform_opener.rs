#[test]
fn open_command_uses_platform_opener() {
    let command = open_command_spec("https://example.com");
    #[cfg(target_os = "macos")]
    {
        assert_eq!(command.program, "open");
        assert_eq!(command.args, vec!["https://example.com"]);
    }
    #[cfg(target_os = "windows")]
    {
        assert_eq!(command.program, "cmd");
        assert_eq!(command.args, vec!["/C", "start", "", "https://example.com"]);
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        assert_eq!(command.program, "xdg-open");
        assert_eq!(command.args, vec!["https://example.com"]);
    }
}
