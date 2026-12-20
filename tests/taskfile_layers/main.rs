#[path = "../common/mod.rs"]
mod common;

use std::fs;

use common::{run_cj, temp_path};

fn temp_dir(name: &str) -> std::path::PathBuf {
    let dir = temp_path(name);
    fs::create_dir_all(&dir).unwrap();
    dir
}

include!("layers_replace_tasks_env_and_help_by_precedence.rs");
include!("canonical_base_is_displayed_when_overlays_exist.rs");
include!("override_must_keep_task_arity.rs");
include!("overlay_can_reference_a_task_from_the_base.rs");
include!("base_bump_updates_the_base_when_overlays_are_loaded.rs");
