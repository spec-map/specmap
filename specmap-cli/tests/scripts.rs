use specmap_core::ruby_version::MINIMUM_RUBY;
use specmap_test_utilities::repo_root;
use std::fs;
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::process::{Command, Output, Stdio};
use tempfile::TempDir;

fn docs_only(paths: &[&str]) -> bool {
    let mut child = Command::new(repo_root().join("bin/docs-only"))
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let input: String = paths.iter().map(|path| format!("{path}\n")).collect();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    child.wait().unwrap().success()
}

#[test]
fn docs_only_accepts_markdown_files_at_the_root_and_under_docs() {
    assert!(docs_only(&[
        "README.md",
        "AGENTS.md",
        "docs/developer/guides/ci.md",
        "docs/skills/x/SKILL.md",
    ]));
}

#[test]
fn docs_only_rejects_a_file_that_is_not_markdown_next_to_markdown() {
    assert!(!docs_only(&["README.md", "bin/ci"]));
}

#[test]
fn docs_only_rejects_a_diagram_under_docs() {
    assert!(!docs_only(&["docs/diagram.svg"]));
}

#[test]
fn docs_only_rejects_rust_source() {
    assert!(!docs_only(&["specmap-core/src/selection.rs"]));
}

#[test]
fn docs_only_treats_markdown_in_the_example_app_as_code() {
    assert!(!docs_only(&["examples/rails_app/README.md"]));
}

#[test]
fn docs_only_rejects_an_empty_change_list() {
    assert!(!docs_only(&[]));
}

fn check_ruby_with(body: &str) -> Output {
    let bin: TempDir = tempfile::Builder::new()
        .prefix("fake-ruby-")
        .tempdir()
        .unwrap();
    let ruby = bin.path().join("ruby");
    fs::write(&ruby, format!("#!/bin/sh\n{body}\n")).unwrap();
    fs::set_permissions(&ruby, fs::Permissions::from_mode(0o755)).unwrap();
    let path = format!(
        "{}:{}",
        bin.path().display(),
        std::env::var("PATH").unwrap_or_default()
    );
    Command::new(repo_root().join("bin/check-ruby"))
        .env("PATH", path)
        .output()
        .unwrap()
}

fn check_with_version(version: &str) -> Output {
    check_ruby_with(&format!("printf '%s' '{version}'"))
}

#[test]
fn check_ruby_passes_for_the_minimum_ruby() {
    assert!(check_with_version(MINIMUM_RUBY).status.success());
}

#[test]
fn check_ruby_passes_for_a_newer_patch_release() {
    assert!(check_with_version("4.0.11").status.success());
}

#[test]
fn check_ruby_passes_for_a_newer_minor_release() {
    assert!(check_with_version("4.1.0").status.success());
}

#[test]
fn check_ruby_fails_for_an_older_ruby() {
    assert_eq!(check_with_version("4.0.2").status.code(), Some(1));
}

#[test]
fn check_ruby_names_the_old_version_and_how_to_pick_a_supported_one() {
    let stderr = String::from_utf8_lossy(&check_with_version("4.0.2").stderr).into_owned();
    assert!(stderr.contains("Ruby 4.0.2"));
    assert!(stderr.contains(&format!("ASDF_RUBY_VERSION={MINIMUM_RUBY}")));
}

#[test]
fn check_ruby_compares_versions_by_number_not_as_text() {
    assert_eq!(check_with_version("4.0.9").status.code(), Some(1));
}

#[test]
fn check_ruby_fails_when_ruby_cannot_report_its_version() {
    let output = check_ruby_with("echo \"asdf: No version is set for command ruby\" >&2; exit 126");
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stderr).contains("could not run ruby"));
}
