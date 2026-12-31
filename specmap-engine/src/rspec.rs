use crate::tracer_gem::{TRACER_ENTRY, TRACER_RSPEC, TracerUnavailable, probe_tracer};
use anyhow::{Context, Result, anyhow};
use specmap_config::{CONFIG_FILE, Config};
use specmap_core::glob::matches_any;
use specmap_core::ruby_version::{UnsupportedRubyError, is_supported_ruby};
use specmap_core::test_map::{merge_traces, specs_without_trace};
use specmap_core::types::{TRACE_PAYLOAD_VERSION, TracePayload};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Instant;

#[derive(Debug, thiserror::Error)]
pub enum RunError {
    #[error(
        "the app had already booted when the tracer started: RUBYOPT did not reach the test process (Spring preloading, or a test_command that resets the environment), so the files read during boot would be missing from the map. The map was left unchanged. Run RSpec without Spring (DISABLE_SPRING=1) and let test_command pass the environment through."
    )]
    LateTracer,
    #[error(
        "RSpec stopped before running every spec (--fail-fast, an interrupt, or an error while loading a spec file), so the specs it never ran would keep only what loading their file touched. The map was left unchanged. Fix any load error above, remove --fail-fast from .rspec and test_command, and let the run finish."
    )]
    RspecStoppedEarly,
    #[error(
        "RSpec ran only the examples matching {filter} (a focused example such as fit or fdescribe, --only-failures, or --tag or -e in .rspec or test_command), so the examples it skipped would keep only what loading their file touched. The map was left unchanged. Remove the focus or the filter and run it again."
    )]
    RspecFiltered { filter: String },
    #[error(
        "RSpec ran in its own dry-run mode (--dry-run in .rspec, in test_command or in SPEC_OPTS): it loaded the spec files and ran no example, so each spec would keep only what loading its file touched. The map was left unchanged. Remove --dry-run and run it again. To preview what specmap would do, use specmap --dry-run instead."
    )]
    RspecDryRun,
    #[error(
        "RSpec exited with {exit_code} and no trace was recorded for {count} of the specs it was asked to run ({shown}{more}), so the map was left unchanged. A spec file that fails to load, or an app that fails to boot, hides what the specs use: saving that would skip specs that should run. Fix the error above and run it again.",
        count = missing.len(),
        shown = missing.iter().take(5).cloned().collect::<Vec<_>>().join(", "),
        more = if missing.len() > 5 { format!(" and {} more", missing.len() - 5) } else { String::new() }
    )]
    IncompleteTrace {
        missing: Vec<String>,
        exit_code: i32,
    },
    #[error(
        "the trace file {name} is not valid JSON ({cause}), so the map was left unchanged. A test process was probably killed while writing it (out of memory, a timeout, a stopped worker). Run it again."
    )]
    UnreadableTrace { name: String, cause: String },
    #[error(
        "the native tracer did not load in a test process, so nothing was recorded and the map was left unchanged. The test command probably runs a different Ruby or a different bundle than the one specmap probed, so the compiled extension does not fit it. Run the specs with the Ruby and the bundle that `ruby -v` and the Gemfile name."
    )]
    NativeTracerNotLoaded,
    #[error(
        "a test process wrote trace payload version {found}, and this specmap reads version {expected}, so nothing was recorded and the map was left unchanged. The test process loaded a different version of the specmap gem than the one specmap probed. Install a gem version that matches, and make the test command use the same bundle.",
        found = found.map_or("none".to_string(), |version| version.to_string()),
        expected = TRACE_PAYLOAD_VERSION
    )]
    TracePayloadVersion { found: Option<u32> },
    #[error(transparent)]
    TracerUnavailable(#[from] TracerUnavailable),
    #[error(transparent)]
    UnsupportedRuby(#[from] UnsupportedRubyError),
    #[error(transparent)]
    Other(#[from] anyhow::Error),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RspecOutput {
    Inherit,
    Stderr,
    Pipe,
}

pub struct RunOptions<'a> {
    pub stdio: RspecOutput,
    pub keep_traces_in: Option<PathBuf>,
    pub debug: &'a dyn Fn(&str, &str),
    pub info: &'a dyn Fn(&str, &str),
}

fn silent(_topic: &str, _message: &str) {}

impl Default for RunOptions<'static> {
    fn default() -> Self {
        Self {
            stdio: RspecOutput::Inherit,
            keep_traces_in: None,
            debug: &silent,
            info: &silent,
        }
    }
}

#[derive(Debug)]
pub struct RunResult {
    pub trace: TracePayload,
    pub failed_specs: Vec<String>,
    pub exit_code: i32,
    pub output: String,
}

pub fn assert_specs_found(specs: &[String], test_globs: &[String], root: &Path) -> Result<()> {
    if specs.is_empty() {
        let globs = serde_json::to_string(test_globs)?;
        return Err(anyhow!(
            "test_globs {globs} matched no spec file in {}: check test_globs in {CONFIG_FILE}",
            root.display()
        ));
    }
    Ok(())
}

fn walk(
    root: &Path,
    relative: &str,
    config: &Config,
    visited: &mut BTreeSet<PathBuf>,
    found: &mut Vec<String>,
) {
    let dir = if relative.is_empty() {
        root.to_path_buf()
    } else {
        root.join(relative)
    };
    let Ok(entries) = fs::read_dir(&dir) else {
        return;
    };
    for entry in entries.filter_map(|entry| entry.ok()) {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        let child = if relative.is_empty() {
            name
        } else {
            format!("{relative}/{name}")
        };
        let path = entry.path();
        let Ok(metadata) = fs::metadata(&path) else {
            continue;
        };
        if metadata.is_dir() {
            let probe = format!("{child}/__specmap_probe__");
            if matches_any(&probe, &config.ignore_globs) {
                continue;
            }
            let canonical = fs::canonicalize(&path).unwrap_or(path);
            if visited.insert(canonical) {
                walk(root, &child, config, visited, found);
            }
        } else if matches_any(&child, &config.test_globs)
            && !matches_any(&child, &config.ignore_globs)
        {
            found.push(child);
        }
    }
}

pub fn discover_specs(root: &Path, config: &Config) -> Result<Vec<String>> {
    let mut visited = BTreeSet::new();
    visited.insert(fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf()));
    let mut found = Vec::new();
    walk(root, "", config, &mut visited, &mut found);
    found.sort();
    Ok(found)
}

pub fn failed_specs_of(named: &[String], ran: &[String], exit_code: i32) -> Vec<String> {
    if exit_code != 0 && named.is_empty() {
        ran.to_vec()
    } else {
        named.to_vec()
    }
}

fn shell_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\\''"))
}

pub fn is_parallel_rspec(command: &[String]) -> bool {
    command
        .iter()
        .any(|part| part == "parallel_rspec" || part.ends_with("/parallel_rspec"))
}

pub fn build_args(command: &[String], tracer_rspec: &str, specs: &[String]) -> Vec<String> {
    let mut args: Vec<String> = command.iter().skip(1).cloned().collect();
    if is_parallel_rspec(command) {
        args.push("-o".to_string());
        args.push(format!("--require {}", shell_quote(tracer_rspec)));
    } else {
        args.push("--require".to_string());
        args.push(tracer_rspec.to_string());
    }
    args.extend(specs.iter().cloned());
    args
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TracerEnv {
    pub ruby_lib: String,
    pub ruby_opt: String,
}

#[cfg(windows)]
const DELIMITER: &str = ";";
#[cfg(not(windows))]
const DELIMITER: &str = ":";

fn joined(parts: &[Option<&str>], separator: &str) -> String {
    parts
        .iter()
        .flatten()
        .filter(|part| !part.is_empty())
        .copied()
        .collect::<Vec<_>>()
        .join(separator)
}

pub fn tracer_env(folders: &str, env: &BTreeMap<String, String>) -> TracerEnv {
    let flag = format!("-r{TRACER_ENTRY}");
    TracerEnv {
        ruby_lib: joined(
            &[Some(folders), env.get("RUBYLIB").map(String::as_str)],
            DELIMITER,
        ),
        ruby_opt: joined(&[env.get("RUBYOPT").map(String::as_str), Some(&flag)], " "),
    }
}

pub fn traced_command(config: &Config, specs: &[String]) -> Vec<String> {
    let mut command = vec![config.test_command[0].clone()];
    command.extend(build_args(&config.test_command, TRACER_RSPEC, specs));
    command
}

fn is_safe_argument(value: &str) -> bool {
    !value.is_empty()
        && value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "_@%+=:,./-".contains(c))
}

pub fn command_line(command: &[String]) -> String {
    command
        .iter()
        .map(|part| {
            if is_safe_argument(part) {
                part.clone()
            } else {
                shell_quote(part)
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn parse_trace(name: &str, text: &str) -> Result<TracePayload, RunError> {
    serde_json::from_str(text).map_err(|error| RunError::UnreadableTrace {
        name: name.to_string(),
        cause: error.to_string(),
    })
}

fn trace_file_names(dir: &Path) -> Vec<String> {
    let Ok(entries) = fs::read_dir(dir) else {
        return vec![];
    };
    let mut names: Vec<String> = entries
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name.starts_with("trace-") && name.ends_with(".json"))
        .collect();
    names.sort();
    names
}

fn keep_traces(from: &Path, to: &Path) -> Result<()> {
    match fs::remove_dir_all(to) {
        Ok(()) => {}
        Err(error) if error.kind() == ErrorKind::NotFound => {}
        Err(error) => return Err(error.into()),
    }
    fs::create_dir_all(to)?;
    for name in trace_file_names(from) {
        fs::copy(from.join(&name), to.join(&name))?;
    }
    Ok(())
}

fn merged_trace_line(trace: &TracePayload) -> String {
    format!(
        "merged: {} specs, {} boot files, {} indirect dependencies, {} failing, Ruby {}",
        trace.specs.len(),
        trace.root.len(),
        trace.indirect_dependencies.len(),
        trace.failed.as_ref().map_or(0, Vec::len),
        trace.ruby_version.as_deref().unwrap_or("unknown")
    )
}

fn read_traces(dir: &Path, debug: &dyn Fn(&str, &str)) -> Result<TracePayload, RunError> {
    let mut traces = Vec::new();
    for name in trace_file_names(dir) {
        let text = fs::read_to_string(dir.join(&name))
            .with_context(|| format!("could not read the trace file {name}"))?;
        debug("traces", &format!("read {name} ({} bytes)", text.len()));
        let trace = parse_trace(&name, &text)?;
        if trace.payload_version != Some(TRACE_PAYLOAD_VERSION) {
            return Err(RunError::TracePayloadVersion {
                found: trace.payload_version,
            });
        }
        traces.push(trace);
    }
    let merged = merge_traces(&traces);
    debug("traces", &merged_trace_line(&merged));
    Ok(merged)
}

fn child_stdout(stdio: RspecOutput) -> Result<Stdio> {
    match stdio {
        RspecOutput::Inherit => Ok(Stdio::inherit()),
        RspecOutput::Pipe => Ok(Stdio::piped()),
        RspecOutput::Stderr => {
            #[cfg(unix)]
            {
                use std::os::fd::AsFd;
                Ok(Stdio::from(std::io::stderr().as_fd().try_clone_to_owned()?))
            }
            #[cfg(not(unix))]
            {
                Ok(Stdio::inherit())
            }
        }
    }
}

fn seconds(duration: std::time::Duration) -> String {
    format!("{:.2}s", duration.as_secs_f64())
}

pub fn run_traced(
    root: &Path,
    config: &Config,
    specs: &[String],
    options: RunOptions,
) -> Result<RunResult, RunError> {
    let work = tempfile::Builder::new()
        .prefix("specmap-")
        .tempdir()
        .context("could not create a work folder")?;
    let trace_dir = work.path().join("traces");
    let (gem, cached) = probe_tracer(root, config)?;
    (options.debug)(
        "rspec",
        &format!(
            "specmap gem {}, trace payload version {} ({})",
            gem.gem_version,
            gem.payload_version,
            if cached {
                "from the probe cache"
            } else {
                "probed"
            }
        ),
    );
    let command = traced_command(config, specs);
    let (program, args) = command
        .split_first()
        .expect("a traced command has a program");

    let mut base_env: BTreeMap<String, String> = std::env::vars().collect();
    base_env.extend(config.env.clone());
    let tracer = tracer_env(&gem.load_paths.join(DELIMITER), &base_env);
    let added: Vec<(&str, String)> = vec![
        ("RUBYLIB", tracer.ruby_lib),
        ("RUBYOPT", tracer.ruby_opt),
        ("SPECMAP_ROOT", root.to_string_lossy().into_owned()),
        (
            "SPECMAP_TRACE_DIR",
            trace_dir.to_string_lossy().into_owned(),
        ),
    ];

    (options.debug)("rspec", &format!("command: {}", command_line(&command)));
    for (name, value) in &added {
        (options.debug)("rspec", &format!("env {name}={value}"));
    }

    let mut child = Command::new(program);
    child
        .args(args)
        .current_dir(root)
        .envs(&config.env)
        .envs(added.iter().map(|(name, value)| (*name, value)))
        .stdout(child_stdout(options.stdio)?);
    if options.stdio == RspecOutput::Pipe {
        child.stdin(Stdio::null()).stderr(Stdio::piped());
    }

    let started = Instant::now();
    let finished = child
        .spawn()
        .and_then(|process| process.wait_with_output())
        .map_err(|error| anyhow!("could not start the test command {program:?}: {error}"))?;
    let exit_code = finished.status.code().unwrap_or(1);
    let took = seconds(started.elapsed());
    (options.debug)("rspec", &format!("exited with {exit_code} in {took}"));
    (options.info)("rspec", &format!("RSpec exited with {exit_code} in {took}"));

    if let Some(keep) = &options.keep_traces_in {
        keep_traces(&trace_dir, keep)?;
    }
    let trace = read_traces(&trace_dir, options.debug)?;
    if let Some(version) = trace.ruby_version.as_deref()
        && !is_supported_ruby(version)
    {
        return Err(UnsupportedRubyError::new(version).into());
    }
    if trace.native_tracer_missing == Some(true) {
        return Err(RunError::NativeTracerNotLoaded);
    }
    if trace.app_booted_before_tracer == Some(true) {
        return Err(RunError::LateTracer);
    }
    let missing = specs_without_trace(&trace, specs);
    if exit_code != 0 && !missing.is_empty() {
        return Err(RunError::IncompleteTrace { missing, exit_code });
    }
    if trace.rspec_stopped_early == Some(true) {
        return Err(RunError::RspecStoppedEarly);
    }
    if let Some(filter) = trace.rspec_inclusion_filter.clone()
        && !filter.is_empty()
    {
        return Err(RunError::RspecFiltered { filter });
    }
    if trace.rspec_dry_run == Some(true) {
        return Err(RunError::RspecDryRun);
    }
    let named = trace.failed.clone().unwrap_or_default();
    let output = if options.stdio == RspecOutput::Pipe {
        format!(
            "{}\n{}",
            String::from_utf8_lossy(&finished.stdout),
            String::from_utf8_lossy(&finished.stderr)
        )
    } else {
        String::new()
    };
    Ok(RunResult {
        failed_specs: failed_specs_of(&named, specs, exit_code),
        trace,
        exit_code,
        output,
    })
}

pub fn untraced_command(config: &Config, specs: &[String]) -> Vec<String> {
    config
        .test_command
        .iter()
        .chain(specs.iter())
        .cloned()
        .collect()
}

pub fn run_untraced(
    root: &Path,
    config: &Config,
    specs: &[String],
    stdio: RspecOutput,
) -> Result<i32> {
    let (program, leading) = config
        .test_command
        .split_first()
        .ok_or_else(|| anyhow!("test_command is empty"))?;
    let status = Command::new(program)
        .args(leading)
        .args(specs)
        .current_dir(root)
        .envs(&config.env)
        .stdout(child_stdout(stdio)?)
        .status()
        .map_err(|error| anyhow!("could not start the test command {program:?}: {error}"))?;
    Ok(status.code().unwrap_or(1))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strings(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    fn env(entries: &[(&str, &str)]) -> BTreeMap<String, String> {
        entries
            .iter()
            .map(|(key, value)| (key.to_string(), value.to_string()))
            .collect()
    }

    #[test]
    fn untraced_command_is_the_test_command_followed_by_the_specs() {
        let config = Config {
            test_command: strings(&["bundle", "exec", "rspec"]),
            ..Config::default()
        };
        assert_eq!(
            untraced_command(&config, &strings(&["spec/a_spec.rb", "spec/b_spec.rb"])),
            strings(&[
                "bundle",
                "exec",
                "rspec",
                "spec/a_spec.rb",
                "spec/b_spec.rb"
            ])
        );
    }

    #[test]
    fn build_args_passes_the_tracer_to_rspec_with_require() {
        assert_eq!(
            build_args(
                &strings(&["bundle", "exec", "rspec"]),
                "/r/t.rb",
                &strings(&["spec/a_spec.rb"])
            ),
            strings(&["exec", "rspec", "--require", "/r/t.rb", "spec/a_spec.rb"])
        );
    }

    #[test]
    fn build_args_passes_the_tracer_to_parallel_rspec_through_o_quoted() {
        let command = strings(&["bundle", "exec", "parallel_rspec", "-n", "2"]);
        assert_eq!(
            build_args(&command, "/r s/t'.rb", &strings(&["spec/a_spec.rb"])),
            strings(&[
                "exec",
                "parallel_rspec",
                "-n",
                "2",
                "-o",
                "--require '/r s/t'\\''.rb'",
                "spec/a_spec.rb",
            ])
        );
    }

    #[test]
    fn recognises_parallel_rspec() {
        assert!(is_parallel_rspec(&strings(&[
            "bundle",
            "exec",
            "parallel_rspec"
        ])));
    }

    #[test]
    fn recognises_parallel_rspec_by_path() {
        assert!(is_parallel_rspec(&strings(&["bin/parallel_rspec"])));
    }

    #[test]
    fn does_not_mistake_rspec_for_parallel_rspec() {
        assert!(!is_parallel_rspec(&strings(&["bundle", "exec", "rspec"])));
    }

    #[test]
    fn traced_command_starts_with_the_program_and_the_require_flag() {
        let command = traced_command(&Config::default(), &strings(&["spec/a_spec.rb"]));
        assert_eq!(
            command,
            strings(&[
                "bundle",
                "exec",
                "rspec",
                "--require",
                "specmap/tracer_rspec",
                "spec/a_spec.rb"
            ])
        );
    }

    #[test]
    fn command_line_joins_plain_arguments() {
        assert_eq!(
            command_line(&strings(&["bundle", "exec", "rspec", "spec/a_spec.rb"])),
            "bundle exec rspec spec/a_spec.rb"
        );
    }

    #[test]
    fn command_line_quotes_only_what_a_shell_would_split_or_expand() {
        assert_eq!(
            command_line(&strings(&[
                "parallel_rspec",
                "-o",
                "--require '/r/t.rb'",
                "spec/a b_spec.rb"
            ])),
            "parallel_rspec -o '--require '\\''/r/t.rb'\\''' 'spec/a b_spec.rb'"
        );
    }

    #[test]
    fn fr14_tracer_env_requires_the_tracer_by_name_so_a_space_in_the_path_cannot_break_rubyopt() {
        let env = tracer_env("/Users/Jane Doe/gems/specmap/lib", &BTreeMap::new());
        assert_eq!(
            env,
            TracerEnv {
                ruby_lib: "/Users/Jane Doe/gems/specmap/lib".to_string(),
                ruby_opt: "-rspecmap/tracer_entry".to_string(),
            }
        );
    }

    #[test]
    fn fr14_tracer_env_has_no_space_in_rubyopt_by_itself() {
        assert!(
            !tracer_env("/Users/Jane Doe/lib", &BTreeMap::new())
                .ruby_opt
                .contains(' ')
        );
    }

    #[test]
    fn tracer_env_keeps_the_rubylib_and_rubyopt_already_set_with_the_gem_folders_first() {
        assert_eq!(
            tracer_env(
                "/gems/specmap/lib:/gems/specmap/ext",
                &env(&[("RUBYLIB", "/own/lib"), ("RUBYOPT", "-W0")])
            ),
            TracerEnv {
                ruby_lib: "/gems/specmap/lib:/gems/specmap/ext:/own/lib".to_string(),
                ruby_opt: "-W0 -rspecmap/tracer_entry".to_string(),
            }
        );
    }

    #[test]
    fn assert_specs_found_passes_when_test_globs_matched_spec_files() {
        assert!(
            assert_specs_found(
                &strings(&["spec/a_spec.rb"]),
                &strings(&["spec/**/*_spec.rb"]),
                Path::new("/app")
            )
            .is_ok()
        );
    }

    #[test]
    fn assert_specs_found_fails_naming_test_globs_when_they_matched_no_spec_file() {
        let error = assert_specs_found(&[], &strings(&["specs/**/*_spec.rb"]), Path::new("/app"))
            .unwrap_err();
        assert_eq!(
            error.to_string(),
            "test_globs [\"specs/**/*_spec.rb\"] matched no spec file in /app: check test_globs in .specmap/specmap.yml"
        );
    }

    #[test]
    fn discover_specs_leaves_out_spec_files_that_ignore_globs_matches() {
        let root = tempfile::tempdir().unwrap();
        for file in [
            "spec/a_spec.rb",
            "spec/slow/b_spec.rb",
            "vendor/gem/spec/c_spec.rb",
        ] {
            let path = root.path().join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, "").unwrap();
        }
        let config = Config {
            test_globs: strings(&["**/*_spec.rb"]),
            ignore_globs: strings(&["vendor/**", "spec/slow/**"]),
            ..Config::default()
        };
        assert_eq!(
            discover_specs(root.path(), &config).unwrap(),
            strings(&["spec/a_spec.rb"])
        );
    }

    #[test]
    fn discover_specs_skips_hidden_folders() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join(".hidden/spec/a_spec.rb");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, "").unwrap();
        assert_eq!(
            discover_specs(root.path(), &Config::default()).unwrap(),
            Vec::<String>::new()
        );
    }

    #[test]
    fn discover_specs_returns_them_sorted() {
        let root = tempfile::tempdir().unwrap();
        for file in ["spec/b_spec.rb", "spec/a_spec.rb"] {
            let path = root.path().join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, "").unwrap();
        }
        assert_eq!(
            discover_specs(root.path(), &Config::default()).unwrap(),
            strings(&["spec/a_spec.rb", "spec/b_spec.rb"])
        );
    }

    #[test]
    fn failed_specs_of_keeps_the_specs_rspec_named_as_failing() {
        assert_eq!(
            failed_specs_of(
                &strings(&["spec/a_spec.rb"]),
                &strings(&["spec/a_spec.rb", "spec/b_spec.rb"]),
                1
            ),
            strings(&["spec/a_spec.rb"])
        );
    }

    #[test]
    fn failed_specs_of_names_no_spec_after_a_green_run() {
        assert_eq!(
            failed_specs_of(&[], &strings(&["spec/a_spec.rb"]), 0),
            Vec::<String>::new()
        );
    }

    #[test]
    fn failed_specs_of_counts_every_spec_that_ran_when_rspec_exits_non_zero_and_names_none() {
        let ran = strings(&["spec/a_spec.rb", "spec/b_spec.rb"]);
        assert_eq!(failed_specs_of(&[], &ran, 1), ran);
    }

    #[test]
    fn parse_trace_reads_a_complete_trace_file() {
        let trace = parse_trace(
            "trace-1.json",
            r#"{"root": ["a.rb"], "specs": {}, "indirect_dependencies": {}}"#,
        )
        .unwrap();
        assert_eq!(trace.root, strings(&["a.rb"]));
    }

    #[test]
    fn parse_trace_names_the_file_and_the_likely_cause_when_the_trace_was_cut_short() {
        let message = parse_trace("trace-4821.json", "{\"root\": [")
            .unwrap_err()
            .to_string();
        assert!(message.starts_with("the trace file trace-4821.json is not valid JSON ("));
        assert!(message.ends_with(
            "), so the map was left unchanged. A test process was probably killed while writing it (out of memory, a timeout, a stopped worker). Run it again."
        ));
    }

    #[test]
    fn incomplete_trace_lists_the_first_five_and_counts_the_rest() {
        let error = RunError::IncompleteTrace {
            missing: (1..=7).map(|n| format!("s{n}")).collect(),
            exit_code: 1,
        };
        assert!(
            error
                .to_string()
                .contains("7 of the specs it was asked to run (s1, s2, s3, s4, s5 and 2 more)")
        );
    }
}
