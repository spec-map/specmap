use std::path::Path;
use std::process::Command;

pub fn git_in(root: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .args([
            "-c",
            "user.name=sandbox",
            "-c",
            "user.email=sandbox@example.com",
        ])
        .args(args)
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "git {args:?} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout)
        .trim_end()
        .to_string()
}

pub fn git(root: &Path, args: &[&str]) -> String {
    git_in(root, args)
}
