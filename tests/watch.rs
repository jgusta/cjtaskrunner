#![cfg(unix)]

mod common;

use common::temp_path;
use std::fs;
use std::io;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::thread;
use std::time::{Duration, Instant};

fn run_count(path: &std::path::Path) -> usize {
    fs::read_to_string(path).unwrap_or_default().lines().count()
}

struct Watcher(Child);

impl Watcher {
    fn shutdown(&mut self) -> io::Result<Option<ExitStatus>> {
        if let Some(status) = self.0.try_wait()? {
            return Ok(Some(status));
        }
        // Exercise CJTaskrunner's child cleanup through its Ctrl-C handler.
        if unsafe { libc::kill(self.0.id() as libc::pid_t, libc::SIGINT) } == -1 {
            return Err(io::Error::last_os_error());
        }
        let deadline = Instant::now() + Duration::from_secs(5);
        while Instant::now() < deadline {
            if let Some(status) = self.0.try_wait()? {
                return Ok(Some(status));
            }
            thread::sleep(Duration::from_millis(50));
        }
        Ok(None)
    }
}

impl Drop for Watcher {
    fn drop(&mut self) {
        if !matches!(self.shutdown(), Ok(Some(_))) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
}

#[test]
fn watch_starts_one_line_then_restarts_after_debounced_changes() {
    let dir = temp_path("watch-debounce");
    fs::create_dir_all(&dir).expect("mkdir");
    fs::write(dir.join("watched.txt"), "start").expect("watched");
    fs::write(
        dir.join("serve.sh"),
        r#"#!/bin/sh
watcher_pid=$PPID
printf '%s\n' "$$" >> runs.txt
while [ "$watcher_pid" -gt 1 ] && kill -0 "$watcher_pid" 2>/dev/null; do
  sleep 1
done
"#,
    )
    .expect("write serve script");
    fs::write(
        dir.join("cjtasks"),
        r#"run:
  @watch watched.txt
    sh serve.sh
"#,
    )
    .expect("write cjtasks");

    let child = Command::new(env!("CARGO_BIN_EXE_cj"))
        .arg("run")
        .current_dir(&dir)
        .env("NO_COLOR", "1")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn cj watch");
    let mut watcher = Watcher(child);

    let runs = dir.join("runs.txt");
    let start = Instant::now();
    while run_count(&runs) < 1 && start.elapsed() < Duration::from_secs(5) {
        thread::sleep(Duration::from_millis(50));
    }
    assert_eq!(run_count(&runs), 1, "initial watch block should run once");

    fs::write(dir.join("watched.txt"), "change 1").expect("change 1");
    thread::sleep(Duration::from_millis(250));
    fs::write(dir.join("watched.txt"), "change 2").expect("change 2");
    thread::sleep(Duration::from_millis(250));
    fs::write(dir.join("watched.txt"), "change 3").expect("change 3");

    thread::sleep(Duration::from_secs(2));
    assert_eq!(
        run_count(&runs),
        1,
        "watch line should not restart before the debounce window ends"
    );

    let start = Instant::now();
    while run_count(&runs) < 2 && start.elapsed() < Duration::from_secs(5) {
        thread::sleep(Duration::from_millis(100));
    }
    assert_eq!(
        run_count(&runs),
        2,
        "change burst should collapse to one run"
    );

    let status = watcher
        .shutdown()
        .expect("interrupt watcher")
        .expect("watcher should exit after Ctrl-C");
    assert_eq!(status.code(), Some(130));

    assert_eq!(
        run_count(&runs),
        2,
        "no extra run should be scheduled for the collapsed burst"
    );
    for pid in fs::read_to_string(&runs).expect("read action PIDs").lines() {
        let pid = pid.parse::<libc::pid_t>().expect("parse action PID");
        assert_eq!(unsafe { libc::kill(pid, 0) }, -1, "action {pid} survived");
        assert_eq!(io::Error::last_os_error().raw_os_error(), Some(libc::ESRCH));
    }
    fs::remove_dir_all(dir).expect("cleanup");
}
