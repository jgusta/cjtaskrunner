#[path = "../common/mod.rs"]
mod common;

use common::{assert_success, run_cj, temp_path};
use std::fs;

include!("run_flag_executes_one_line_task_without_taskfile.rs");
