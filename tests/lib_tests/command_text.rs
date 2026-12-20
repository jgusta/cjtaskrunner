#[cfg(unix)]
use crate::command_text::should_isolate_child_process_group;
use crate::command_text::{
    contains_variable_interpolation, open_command_spec, unescape_variable_literals,
};

include!("command_text/detects_unescaped_variable_interpolation.rs");
include!("command_text/unescapes_literal_variable_markers.rs");
include!("command_text/open_command_uses_platform_opener.rs");
include!("command_text/terminal_commands_stay_in_the_foreground_process_group.rs");
include!("command_text/variable_interpolation_distinguishes_absent_empty_and_present_values.rs");
