use crate::bounded::{first_line, output_within};
use crate::ruby::RUBY_PROBE_LIMIT;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use specmap_config::Config;
use specmap_core::types::TRACE_PAYLOAD_VERSION;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

pub const TRACER_ENTRY: &str = "specmap/tracer_entry";
pub const TRACER_RSPEC: &str = "specmap/tracer_rspec";

static WRITES: AtomicU64 = AtomicU64::new(0);

const IDENTITY: &str = "print [RUBY_VERSION, RUBY_PLATFORM, RbConfig.ruby].join(':')";
const PROBE: &str = "require 'specmap/probe'; Specmap::Probe.print";

#[derive(Debug, thiserror::Error)]
#[error(
    "the tracer is not available: {reason}. specmap traces with the `specmap` gem: add `gem \"specmap\"` to the test group of the project's Gemfile, run bundle install, and check that it compiled (it needs a C compiler and the Ruby headers). Nothing was recorded."
)]
pub struct TracerUnavailable {
    pub reason: String,
}

impl TracerUnavailable {
    pub fn new(reason: impl Into<String>) -> Self {
        Self {
            reason: reason.into(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GemProbe {
    pub gem_version: String,
    pub payload_version: u32,
    pub native: bool,
    pub native_error: Option<String>,
    #[serde(default)]
    pub load_paths: Vec<String>,
}

pub fn probe_command(has_gemfile: bool) -> Vec<String> {
    let mut command: Vec<String> = if has_gemfile {
        vec!["bundle".to_string(), "exec".to_string()]
    } else {
        vec![]
    };
    command.extend(["ruby".to_string(), "-e".to_string(), PROBE.to_string()]);
    command
}

pub fn judge_probe(probe: &GemProbe) -> Result<(), TracerUnavailable> {
    if probe.payload_version != TRACE_PAYLOAD_VERSION {
        return Err(TracerUnavailable::new(format!(
            "the specmap gem {} writes trace payload version {}, and this specmap reads version {TRACE_PAYLOAD_VERSION}: install a gem version that matches",
            probe.gem_version, probe.payload_version
        )));
    }
    if !probe.native {
        return Err(TracerUnavailable::new(format!(
            "the gem's native extension did not load ({})",
            probe.native_error.as_deref().unwrap_or("no reason given")
        )));
    }
    Ok(())
}

pub fn parse_probe(stdout: &[u8]) -> Result<GemProbe, TracerUnavailable> {
    let text = String::from_utf8_lossy(stdout);
    let line = text
        .lines()
        .rev()
        .find(|line| line.trim_start().starts_with('{'));
    line.and_then(|line| serde_json::from_str(line).ok())
        .ok_or_else(|| TracerUnavailable::new("the gem did not answer its probe"))
}

fn identity_of_ruby(root: &Path, config: &Config) -> Option<String> {
    let output = output_within(
        Command::new("ruby")
            .args(["-e", IDENTITY])
            .current_dir(root)
            .envs(&config.env),
        RUBY_PROBE_LIMIT,
    )
    .ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).trim().to_string())
}

pub fn cache_key(
    root: &Path,
    gemfile: &[u8],
    lockfile: &[u8],
    env: &std::collections::BTreeMap<String, String>,
    ruby: &str,
) -> String {
    let mut digest = Sha256::new();
    digest.update(root.to_string_lossy().as_bytes());
    digest.update([0]);
    digest.update(gemfile);
    digest.update([0]);
    digest.update(lockfile);
    digest.update([0]);
    for (name, value) in env {
        digest.update(format!("{name}={value}").as_bytes());
        digest.update([0]);
    }
    digest.update(ruby.as_bytes());
    digest.update([0]);
    digest.update(TRACE_PAYLOAD_VERSION.to_le_bytes());
    digest
        .finalize()
        .iter()
        .take(10)
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn cache_file(root: &Path, config: &Config) -> Option<PathBuf> {
    let gemfile = fs::read(root.join("Gemfile")).ok()?;
    let lockfile = fs::read(root.join("Gemfile.lock")).unwrap_or_default();
    let ruby = identity_of_ruby(root, config)?;
    let key = cache_key(root, &gemfile, &lockfile, &config.env, &ruby);
    Some(std::env::temp_dir().join(format!("specmap-gem-probe-{key}.json")))
}

pub fn still_valid(probe: &GemProbe) -> bool {
    probe.native
        && !probe.load_paths.is_empty()
        && probe.load_paths.iter().all(|path| Path::new(path).is_dir())
        && probe.load_paths.iter().any(|path| {
            fs::read_dir(path).is_ok_and(|entries| {
                entries.flatten().any(|entry| {
                    entry
                        .file_name()
                        .to_string_lossy()
                        .starts_with("specmap_native.")
                })
            })
        })
}

fn read_cache(file: &Path) -> Option<GemProbe> {
    let probe: GemProbe = serde_json::from_slice(&fs::read(file).ok()?).ok()?;
    (judge_probe(&probe).is_ok() && still_valid(&probe)).then_some(probe)
}

fn write_cache(file: &Path, probe: &GemProbe) {
    let Ok(text) = serde_json::to_string(probe) else {
        return;
    };
    let partial = file.with_extension(format!(
        "{}-{}.partial",
        std::process::id(),
        WRITES.fetch_add(1, Ordering::Relaxed)
    ));
    if fs::write(&partial, text).is_ok() && fs::rename(&partial, file).is_err() {
        let _ = fs::remove_file(&partial);
    }
}

pub fn run_probe(root: &Path, config: &Config) -> Result<GemProbe, TracerUnavailable> {
    let command = probe_command(root.join("Gemfile").is_file());
    let (program, arguments) = command
        .split_first()
        .expect("a probe command has a program");
    let output = output_within(
        Command::new(program)
            .args(arguments)
            .current_dir(root)
            .envs(&config.env),
        RUBY_PROBE_LIMIT,
    )
    .map_err(|error| {
        TracerUnavailable::new(format!("could not ask the gem for its probe: {error}"))
    })?;
    if !output.status.success() {
        return Err(TracerUnavailable::new(format!(
            "the gem could not be loaded (exit {}): {}",
            output.status.code().unwrap_or(1),
            first_line(&output.stderr).unwrap_or_else(|| "no error output".to_string())
        )));
    }
    let probe = parse_probe(&output.stdout)?;
    judge_probe(&probe)?;
    Ok(probe)
}

pub fn probe_tracer(root: &Path, config: &Config) -> Result<(GemProbe, bool), TracerUnavailable> {
    let cache = cache_file(root, config);
    if let Some(probe) = cache.as_deref().and_then(read_cache) {
        return Ok((probe, true));
    }
    let probe = run_probe(root, config)?;
    if let Some(file) = &cache {
        write_cache(file, &probe);
    }
    Ok((probe, false))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strings(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    fn probe(payload_version: u32, native: bool) -> GemProbe {
        GemProbe {
            gem_version: "0.1.0".to_string(),
            payload_version,
            native,
            native_error: Some("cannot load such file -- specmap_native".to_string()),
            load_paths: vec![],
        }
    }

    #[test]
    fn probes_through_bundler_when_the_project_has_a_gemfile() {
        assert_eq!(
            probe_command(true),
            strings(&["bundle", "exec", "ruby", "-e", PROBE])
        );
    }

    #[test]
    fn probes_with_plain_ruby_when_the_project_has_no_gemfile() {
        assert_eq!(probe_command(false), strings(&["ruby", "-e", PROBE]));
    }

    #[test]
    fn accepts_a_gem_with_the_native_extension_and_this_payload_version() {
        assert!(judge_probe(&probe(TRACE_PAYLOAD_VERSION, true)).is_ok());
    }

    #[test]
    fn refuses_a_gem_with_another_payload_version_and_names_both() {
        let error = judge_probe(&probe(TRACE_PAYLOAD_VERSION + 1, true)).unwrap_err();
        assert!(
            error
                .reason
                .contains("version 2, and this specmap reads version 1")
        );
    }

    #[test]
    fn refuses_a_gem_whose_native_extension_did_not_load_and_says_why() {
        let error = judge_probe(&probe(TRACE_PAYLOAD_VERSION, false)).unwrap_err();
        assert!(
            error
                .reason
                .contains("cannot load such file -- specmap_native")
        );
    }

    #[test]
    fn reads_the_probe_line_after_other_output() {
        let stdout = b"warning: something\n{\"gem_version\":\"0.1.0\",\"payload_version\":1,\"native\":true,\"native_error\":null}\n";
        assert_eq!(parse_probe(stdout).unwrap().gem_version, "0.1.0");
    }

    #[test]
    fn refuses_output_with_no_probe_line() {
        assert!(parse_probe(b"hello\n").is_err());
    }

    fn working(load_paths: Vec<String>) -> GemProbe {
        GemProbe {
            gem_version: "0.1.0".to_string(),
            payload_version: TRACE_PAYLOAD_VERSION,
            native: true,
            native_error: None,
            load_paths,
        }
    }

    fn key(gemfile: &str, lockfile: &str, ruby: &str) -> String {
        cache_key(
            Path::new("/app"),
            gemfile.as_bytes(),
            lockfile.as_bytes(),
            &std::collections::BTreeMap::new(),
            ruby,
        )
    }

    #[test]
    fn the_cache_key_is_the_same_for_the_same_project_and_ruby() {
        assert_eq!(key("g", "l", "4.0.10"), key("g", "l", "4.0.10"));
    }

    #[test]
    fn the_cache_key_changes_when_the_lockfile_changes() {
        assert_ne!(key("g", "l1", "4.0.10"), key("g", "l2", "4.0.10"));
    }

    #[test]
    fn the_cache_key_changes_when_the_gemfile_changes() {
        assert_ne!(key("g1", "l", "4.0.10"), key("g2", "l", "4.0.10"));
    }

    #[test]
    fn the_cache_key_changes_when_the_ruby_changes() {
        assert_ne!(key("g", "l", "4.0.10"), key("g", "l", "4.0.11"));
    }

    #[test]
    fn a_cached_probe_is_valid_while_its_load_paths_hold_the_native_extension() {
        let folder = tempfile::tempdir().unwrap();
        fs::write(folder.path().join("specmap_native.bundle"), "").unwrap();
        let probe = working(vec![folder.path().to_string_lossy().into_owned()]);
        assert!(still_valid(&probe));
    }

    #[test]
    fn a_cached_probe_is_stale_once_a_load_path_is_gone() {
        let probe = working(vec!["/specmap-no-such-folder".to_string()]);
        assert!(!still_valid(&probe));
    }

    #[test]
    fn a_cached_probe_is_stale_when_the_native_extension_is_missing() {
        let folder = tempfile::tempdir().unwrap();
        let probe = working(vec![folder.path().to_string_lossy().into_owned()]);
        assert!(!still_valid(&probe));
    }

    #[test]
    fn a_probe_with_no_load_paths_is_never_trusted_from_the_cache() {
        assert!(!still_valid(&working(vec![])));
    }
}
