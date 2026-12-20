use std::fs;
use std::path::Path;

pub(super) fn write_taskfile(dir: &Path, source: &str) {
    fs::write(dir.join("cjtasks"), source).expect("write cjtasks");
}
