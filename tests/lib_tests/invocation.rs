use super::*;

include!("invocation/resolves_single_arg_from_current_directory.rs");
include!("invocation/resolves_two_arg_directory_and_direct_file.rs");
include!("invocation/resolves_single_directory_or_taskfile_as_a_listing.rs");
include!("invocation/resolves_task_arguments_with_and_without_explicit_location.rs");
include!("invocation/task_arguments_bind_locally_and_restore_previous_values.rs");
include!("invocation/task_argument_bindings_restore_after_failure_and_error.rs");
include!("invocation/task_argument_arity_is_validated_before_execution.rs");
include!("invocation/task_directive_forwards_interpolated_arguments.rs");
include!("invocation/rejects_parameterized_tasks_in_await.rs");
include!("invocation/rejects_unrecognized_taskfile_name.rs");
include!("invocation/bare_relative_task_file_runs_from_current_directory.rs");
include!("invocation/no_args_lists_discovered_tasks.rs");
include!("invocation/help_command_prints_top_level_and_task_help.rs");
include!("invocation/rejects_help_without_colon.rs");
include!("invocation/default_task_runs_by_name.rs");
