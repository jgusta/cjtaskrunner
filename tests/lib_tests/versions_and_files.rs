use super::*;

include!("versions_and_files/version_bump_directives_record_single_bump_kind_for_conditionals.rs");
include!("versions_and_files/version_bump_directive_interpolates_version_name.rs");
include!("versions_and_files/negative_version_condition_inverts_version_condition.rs");
include!("versions_and_files/unbumped_without_arguments_matches_when_no_version_was_bumped.rs");
include!("versions_and_files/version_bump_directives_reject_second_bump_for_same_version.rs");
include!("versions_and_files/version_conditionals_use_semver_precedence.rs");
include!("versions_and_files/version_directive_is_header_only.rs");
include!("versions_and_files/filesystem_directives_copy_create_and_rename.rs");
include!("versions_and_files/rename_cannot_move_between_directories.rs");
include!("versions_and_files/task_names_cannot_conflict_with_directories.rs");
include!(
    "versions_and_files/install_copies_directory_contents_and_makes_single_files_executable.rs"
);
include!("versions_and_files/install_reports_invalid_paths_with_context.rs");
include!("versions_and_files/eval_dispatches_only_allowed_version_operations.rs");
