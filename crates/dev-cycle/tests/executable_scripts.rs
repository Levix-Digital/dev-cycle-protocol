//! The documented install and run commands call these scripts directly (`install.sh`,
//! `dev-cycle-protocol/bin/dev-cycle`), so Git must store them as executable (mode 100755);
//! otherwise a clone on macOS or Linux answers "Permission denied".

use std::process::Command;

const SCRIPTS: &[&str] = &["install.sh", "dev-cycle-protocol/bin/dev-cycle"];

#[test]
fn scripts_called_directly_are_executable_in_git() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
    let out = Command::new("git")
        .args(["ls-files", "--stage", "--"])
        .args(SCRIPTS)
        .current_dir(root)
        .output()
        .expect("git ls-files");
    assert!(out.status.success(), "git ls-files failed");
    let listing = String::from_utf8_lossy(&out.stdout);
    for script in SCRIPTS {
        let line = listing
            .lines()
            .find(|l| l.ends_with(&format!("\t{script}")))
            .unwrap_or_else(|| panic!("{script} is not tracked"));
        assert!(
            line.starts_with("100755 "),
            "{script} must be stored as executable (git update-index --chmod=+x {script}): {line}"
        );
    }
}
