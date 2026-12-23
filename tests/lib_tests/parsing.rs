use super::*;

include!("parsing/parses_env_and_tasks.rs");
include!("parsing/parses_version_headers_into_env_entries.rs");
include!("parsing/version_headers_must_be_semver_without_build_metadata.rs");
include!("parsing/rejects_variables_in_descriptions_and_help_text.rs");
include!("parsing/rejects_task_groups_deeper_than_one_nested_level.rs");
include!("parsing/rejects_duplicate_env_entries.rs");
include!("parsing/parses_env_as_plain_task_name.rs");
include!("parsing/rejects_bad_indentation.rs");
include!("parsing/accepts_tabs_when_the_file_uses_tabs_consistently.rs");
