use super::fixture::write_taskfile;
use crate::common::{assert_failure, run_cj, temp_path};
use std::fs;

include!("watch_validation/watch_blocks_reject_await.rs");
include!("watch_validation/watch_blocks_reject_task_calls_that_use_await.rs");
