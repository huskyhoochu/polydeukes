//! `--version` and `-V`: the executable's name and crate version.

use crate::common::Project;

// Catches: a missing spelling, a wrong name or missing newline, or a config load that runs first
// and refuses a directory without a config.
#[test]
fn version_flags_print_the_name_and_crate_version_without_a_config() {
    let project = Project::bare();
    for flag in ["--version", "-V"] {
        assert_eq!(
            project.ok(&[flag]),
            format!("pdks-memory {}\n", env!("CARGO_PKG_VERSION")),
            "{flag}"
        );
    }
}
