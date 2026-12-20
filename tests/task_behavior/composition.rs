use super::fixture::write_taskfile;
use crate::common::{assert_failure, assert_success, run_cj, run_cj_with_env, temp_path};
use std::fs;

include!("composition/task_composition_runs_tasks_and_reports_cycles.rs");
include!("composition/await_block_runs_after_parallel_tasks_succeed.rs");
include!("composition/await_failure_skips_success_block_and_can_be_handled_by_or.rs");
include!("composition/awaited_tasks_isolate_set_and_share_exports.rs");
