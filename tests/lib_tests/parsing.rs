use super::*;

include!("parsing/parses_env_and_tasks.rs");
include!("parsing/parses_task_arguments.rs");
include!("parsing/rejects_invalid_task_argument_declarations.rs");
include!("parsing/parses_version_headers_into_env_entries.rs");
include!("parsing/version_headers_must_be_semver_without_build_metadata.rs");
include!("parsing/parses_top_level_help_and_allows_help_task.rs");
include!("parsing/rejects_variables_in_descriptions_and_help_text.rs");
include!("parsing/rejects_task_groups_deeper_than_one_nested_level.rs");
include!("parsing/rejects_duplicate_env_entries.rs");
include!("parsing/parses_env_as_plain_task_name.rs");
include!("parsing/rejects_env_after_task_definitions.rs");
include!("parsing/rejects_bad_indentation.rs");
include!("parsing/accepts_tabs_when_the_file_uses_tabs_consistently.rs");
include!("parsing/rejects_files_that_mix_leading_spaces_and_tabs.rs");
include!("parsing/rejects_trailing_colon_directives.rs");
include!("parsing/rejects_pasted_shell_line_continuations_and_env_prefixes.rs");
