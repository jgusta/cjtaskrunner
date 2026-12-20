use super::fixture::write_taskfile;
use crate::common::{assert_success, run_cj, temp_path};
use std::fs;

#[test]
fn cd_back_and_task_calls_restore_working_directories() {
    let dir = temp_path("cd-task");
    fs::create_dir_all(dir.join("sub/child")).expect("mkdir");
    write_taskfile(
        &dir,
        r#"run:
  @cd sub
  @task write
  @shell pwd > after-task.txt
write:
  @shell pwd > task-start.txt
  @cd child
  @shell pwd > task-child.txt
"#,
    );

    assert_success(&run_cj(&dir, &["run"]));

    let canonical_sub = fs::canonicalize(dir.join("sub")).expect("sub");
    let canonical_child = fs::canonicalize(dir.join("sub/child")).expect("child");
    assert_eq!(
        fs::canonicalize(
            fs::read_to_string(dir.join("sub/task-start.txt"))
                .expect("task start")
                .trim()
        )
        .expect("task start pwd"),
        canonical_sub
    );
    assert_eq!(
        fs::canonicalize(
            fs::read_to_string(dir.join("sub/child/task-child.txt"))
                .expect("task child")
                .trim()
        )
        .expect("task child pwd"),
        canonical_child
    );
    assert_eq!(
        fs::canonicalize(
            fs::read_to_string(dir.join("sub/after-task.txt"))
                .expect("after task")
                .trim()
        )
        .expect("after task pwd"),
        canonical_sub
    );

    fs::remove_dir_all(dir).expect("cleanup");
}
