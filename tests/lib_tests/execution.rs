use super::*;

include!("execution/discovers_default_cjtasks.rs");
include!("execution/discovers_highest_precedence_overlay_when_cjtasks_is_absent.rs");
include!("execution/local_venv_prepends_bin_to_path.rs");
include!("execution/open_directive_requires_exactly_one_url.rs");
include!("execution/open_directive_only_accepts_http_urls.rs");
include!("execution/task_calls_snapshot_runtime_state_and_resume_callers.rs");
include!("execution/task_exports_update_calling_context.rs");
include!("execution/nested_task_cycle_reports_inner_call_chain.rs");
include!("execution/shared_await_tasks_run_once.rs");
include!("execution/set_is_internal_until_exported.rs");
include!("execution/semicolons_split_same_level_expressions.rs");
include!("execution/semicolons_open_inline_block_bodies.rs");
include!("execution/echo_clean_stop_and_status_chains.rs");
include!("execution/clean_cannot_remove_scope_base_or_parent_directories.rs");
include!("execution/set_block_capture_requires_colon.rs");
include!("execution/cd_and_back_manage_scoped_working_directories.rs");
include!("execution/addpath_prepends_and_exports_from_a_called_task.rs");
