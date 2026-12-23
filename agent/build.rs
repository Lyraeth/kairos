use std::process::Command;

/// Remembers which commit this was built from, so `kairos update` knows whether it is current.
fn main() {
    let commit = Command::new("git")
        .args(["rev-parse", "HEAD"])
        .output()
        .ok()
        .filter(|output| output.status.success())
        .and_then(|output| String::from_utf8(output.stdout).ok())
        .unwrap_or_default();

    println!("cargo:rustc-env=KAIROS_COMMIT={}", commit.trim());
    // This log grows with every commit, checkout, and pull...
    println!("cargo:rerun-if-changed=../.git/logs/HEAD");
}
