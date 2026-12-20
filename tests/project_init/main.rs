#[path = "../common/mod.rs"]
mod common;

use common::{assert_failure_contains, assert_success, run_cj, temp_path};
use std::fs;

include!("init_creates_cjtasks_without_overwriting_a_taskfile.rs");
include!("auto_imports_common_task_systems_and_is_idempotent.rs");
