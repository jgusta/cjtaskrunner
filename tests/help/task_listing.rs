use crate::common::{assert_success, run_cj, temp_path};
use std::fs;

include!("task_listing/task_listing_aligns_descriptions_after_widest_visible_task.rs");
include!("task_listing/task_listing_uses_taskfile_path_relative_to_invocation_directory.rs");
