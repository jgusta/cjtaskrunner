use super::fixture::write_taskfile;
use crate::common::{assert_success, run_cj, temp_path};
use std::fs;

#[test]
fn version_bump_directives_update_taskfile_version_headers() {
    let dir = temp_path("version-bump");
    fs::create_dir_all(&dir).expect("mkdir");
    write_taskfile(
        &dir,
        "@version cli 0.1.0\n@version lsp 0.0.1-alpha.1\n@version api 1.2.3\nbump:\n  @set NAME cli\n  @patch $NAME\n  @shell printf %s $VERSION_CLI > cli-version.txt\n  @pre lsp beta.\n  @minor api\n",
    );

    assert_success(&run_cj(&dir, &["bump"]));

    let source = fs::read_to_string(dir.join("cjtasks")).expect("read cjtasks");
    assert!(source.contains("@version cli 0.1.1"));
    assert!(source.contains("@version lsp 0.0.1-beta.0"));
    assert!(source.contains("@version api 1.3.0"));
    assert_eq!(
        fs::read_to_string(dir.join("cli-version.txt")).expect("read captured version"),
        "0.1.1"
    );

    fs::remove_dir_all(dir).expect("cleanup");
}
