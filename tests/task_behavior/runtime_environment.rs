use super::fixture::write_taskfile;
use crate::common::{assert_success, run_cj, temp_path};
use std::fs;

include!("runtime_environment/conditionals_switches_and_runtime_env_mutations_work_together.rs");
include!("runtime_environment/set_capture_blocks_capture_stdout_without_leaking_nested_output.rs");
