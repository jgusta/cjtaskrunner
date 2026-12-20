#[cfg(unix)]
#[test]
fn terminal_commands_stay_in_the_foreground_process_group() {
    assert!(!should_isolate_child_process_group(true, true));
    assert!(should_isolate_child_process_group(true, false));
    assert!(should_isolate_child_process_group(false, true));
}
