use crate::bounded::{first_line, output_within};
use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

pub const RUBY_PROBE_LIMIT: Duration = Duration::from_secs(30);

fn is_version(text: &str) -> bool {
    let parts: Vec<&str> = text.split('.').collect();
    parts.len() == 3
        && parts
            .iter()
            .all(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit()))
}

pub fn probe_ruby_version(
    root: &Path,
    env: &BTreeMap<String, String>,
    limit: Duration,
) -> Result<String, String> {
    let output = output_within(
        Command::new("ruby")
            .args(["-e", "print RUBY_VERSION"])
            .current_dir(root)
            .envs(env),
        limit,
    )
    .map_err(|error| format!("could not ask ruby for its version: {error}"))?;
    let version = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if output.status.success() && is_version(&version) {
        Ok(version)
    } else {
        Err(format!(
            "ruby did not print a version (exit {}): {}",
            output.status.code().unwrap_or(1),
            first_line(&output.stderr).unwrap_or_else(|| "no error output".to_string())
        ))
    }
}

pub fn current_ruby_version(root: &Path, env: &BTreeMap<String, String>) -> Option<String> {
    probe_ruby_version(root, env, RUBY_PROBE_LIMIT).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_version_has_three_numeric_parts() {
        assert!(is_version("4.0.10"));
    }

    #[test]
    fn a_version_with_a_suffix_is_not_a_version() {
        assert!(!is_version("4.0.10-preview"));
    }

    #[test]
    fn a_version_with_two_parts_is_not_a_version() {
        assert!(!is_version("4.0"));
    }

    #[test]
    fn an_empty_text_is_not_a_version() {
        assert!(!is_version(""));
    }
}
