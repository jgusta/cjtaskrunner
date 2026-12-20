use super::fixture::write_taskfile;
use crate::common::{assert_failure, assert_success, run_cj, temp_path};
use std::fs;

include!("interpolation/ordinary_commands_do_not_shell_split_interpolated_values.rs");
include!("interpolation/shell_directive_quotes_interpolated_values.rs");
include!("interpolation/interpolation_requires_variables_unless_a_fallback_is_given.rs");
