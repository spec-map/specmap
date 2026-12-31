use crate::cli::{CliResult, specmap};
use crate::example::{copy_example, example_dir};
use crate::git::git_in;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Once;
use std::sync::atomic::{AtomicUsize, Ordering};
use tempfile::TempDir;

static SANDBOXES_CREATED: AtomicUsize = AtomicUsize::new(0);
static STALE_DATABASES: Once = Once::new();

const DATABASE_LINE: &str = "database: example_test<%= ENV[\"TEST_ENV_NUMBER\"] %>";

pub fn databases(action: &str, names: &[String]) {
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/support/databases.rb");
    let status = Command::new("bundle")
        .args(["exec", "ruby", script, action])
        .args(names)
        .current_dir(example_dir())
        .status()
        .unwrap();
    assert!(status.success());
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordedMeta {
    pub version: u32,
    pub created_at: String,
    pub tool_version: String,
    pub ruby_version: Option<String>,
    pub commit: Option<String>,
    pub counts: BTreeMap<String, usize>,
    pub history: Vec<serde_json::Value>,
}

#[derive(Debug, Clone)]
pub struct RecordedMap {
    pub meta: RecordedMeta,
    pub inventory: BTreeMap<String, String>,
    pub root: Vec<String>,
    pub specs: BTreeMap<String, Vec<String>>,
    pub indirect_dependencies: BTreeMap<String, Vec<String>>,
    pub failed: Vec<String>,
    pub registries: BTreeMap<String, BTreeMap<String, Vec<String>>>,
}

#[derive(Debug, Clone)]
pub struct SuiteResult {
    pub failed: Vec<String>,
    pub exit_code: i32,
}

#[derive(Debug, Clone)]
pub struct SandboxOptions {
    pub workers: usize,
    pub ignored: BTreeMap<String, String>,
    pub parent: Option<PathBuf>,
}

impl Default for SandboxOptions {
    fn default() -> Self {
        Self {
            workers: 1,
            ignored: BTreeMap::new(),
            parent: None,
        }
    }
}

pub struct Sandbox {
    pub root: PathBuf,
    databases: Vec<String>,
    _dir: TempDir,
}

fn database_names(base: &str, workers: usize) -> Vec<String> {
    (0..workers)
        .map(|index| {
            if index == 0 {
                base.to_string()
            } else {
                format!("{base}{}", index + 1)
            }
        })
        .collect()
}

impl Sandbox {
    pub fn create(options: SandboxOptions) -> Sandbox {
        STALE_DATABASES.call_once(|| databases("drop-stale", &[]));
        let mut builder = tempfile::Builder::new();
        builder.prefix("specmap-sandbox-");
        let dir = match &options.parent {
            Some(parent) => {
                fs::create_dir_all(parent).unwrap();
                builder.tempdir_in(parent).unwrap()
            }
            None => builder.tempdir().unwrap(),
        };
        let root = dir.path().to_path_buf();
        let number = SANDBOXES_CREATED.fetch_add(1, Ordering::SeqCst) + 1;
        let database = format!("example_e2e_{}_{number}", std::process::id());
        let names = database_names(&database, options.workers);
        copy_example(&example_dir(), &root).unwrap();
        fs::create_dir_all(root.join("log")).unwrap();
        fs::create_dir_all(root.join("tmp")).unwrap();
        let database_config = root.join("config/database.yml");
        let database_yml = fs::read_to_string(&database_config).unwrap();
        assert!(database_yml.contains(DATABASE_LINE));
        fs::write(
            &database_config,
            database_yml.replace(
                DATABASE_LINE,
                &format!("database: {database}<%= ENV[\"TEST_ENV_NUMBER\"] %>"),
            ),
        )
        .unwrap();
        databases("clone", &names);
        git_in(&root, &["init", "-q"]);
        let mut ignore = vec![
            ".specmap".to_string(),
            "log/*".to_string(),
            "tmp/*".to_string(),
        ];
        ignore.extend(options.ignored.keys().cloned());
        fs::write(root.join(".gitignore"), ignore.join("\n") + "\n").unwrap();
        for (file, content) in &options.ignored {
            let path = root.join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, content).unwrap();
        }
        if options.workers > 1 {
            let config = root.join(".specmap/specmap.yml");
            let text = fs::read_to_string(&config).unwrap();
            let command = format!(
                "test_command: [\"bundle\", \"exec\", \"parallel_rspec\", \"-n\", \"{}\"]",
                options.workers
            );
            let replaced = text
                .lines()
                .map(|line| {
                    if line.starts_with("test_command: ") {
                        command.clone()
                    } else {
                        line.to_string()
                    }
                })
                .collect::<Vec<_>>()
                .join("\n");
            fs::write(config, replaced + "\n").unwrap();
        }
        let sandbox = Sandbox {
            root,
            databases: names,
            _dir: dir,
        };
        sandbox.record();
        sandbox
    }

    pub fn git(&self, args: &[&str]) -> String {
        git_in(&self.root, args)
    }

    pub fn remove(&self, file: &str) {
        let path = self.root.join(file);
        if path.is_dir() {
            let _ = fs::remove_dir_all(path);
        } else {
            let _ = fs::remove_file(path);
        }
    }

    pub fn cli(&self, args: &[&str]) -> CliResult {
        self.cli_with_env(args, &BTreeMap::new())
    }

    pub fn cli_with_env(&self, args: &[&str], env: &BTreeMap<String, String>) -> CliResult {
        let root = self.root.to_string_lossy().into_owned();
        let mut full: Vec<&str> = args.to_vec();
        full.extend(["--root", root.as_str()]);
        specmap(&full, &self.root, env)
    }

    pub fn record(&self) {
        let result = self.cli(&["map"]);
        assert_eq!(
            result.exit_code, 0,
            "specmap map failed:\n{}",
            result.stderr
        );
    }

    pub fn read(&self, file: &str) -> String {
        fs::read_to_string(self.root.join(file)).unwrap()
    }

    pub fn read_if_present(&self, file: &str) -> Option<String> {
        fs::read_to_string(self.root.join(file)).ok()
    }

    pub fn write(&self, file: &str, content: &str) {
        let path = self.root.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }

    pub fn with<T>(&self, files: &[&str], change: impl FnOnce(), run: impl FnOnce() -> T) -> T {
        let before: Vec<(String, Option<String>)> = files
            .iter()
            .map(|file| (file.to_string(), self.read_if_present(file)))
            .collect();
        change();
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(run));
        for (file, content) in &before {
            match content {
                Some(text) => self.write(file, text),
                None => {
                    let _ = fs::remove_file(self.root.join(file));
                }
            }
        }
        match result {
            Ok(value) => value,
            Err(panic) => std::panic::resume_unwind(panic),
        }
    }

    fn section<T: serde::de::DeserializeOwned>(&self, name: &str) -> T {
        serde_json::from_str(&self.read(&format!(".specmap/map/{name}.json"))).unwrap()
    }

    pub fn test_map(&self) -> RecordedMap {
        RecordedMap {
            meta: self.section("meta"),
            inventory: self.section("fingerprints"),
            root: self.section("boot-files"),
            specs: self.section("dependencies"),
            indirect_dependencies: self.section("indirect-dependencies"),
            failed: self.section("failed"),
            registries: self.section("registries"),
        }
    }

    pub fn selection(&self) -> serde_json::Value {
        let result = self.cli(&["plan", "--json"]);
        assert_eq!(
            result.exit_code, 0,
            "specmap plan failed:\n{}",
            result.stderr
        );
        serde_json::from_str(&result.stdout).unwrap()
    }

    fn rspec(&self, specs: &[&str], json_out: Option<&Path>) -> i32 {
        let mut command = Command::new("bundle");
        command.args(["exec", "rspec"]);
        if let Some(path) = json_out {
            command.args(["--format", "json", "--out"]).arg(path);
        }
        command
            .args(specs)
            .current_dir(&self.root)
            .env("RAILS_ENV", "test")
            .status()
            .unwrap()
            .code()
            .unwrap_or(1)
    }

    pub fn run_specs(&self, specs: &[&str]) -> i32 {
        self.rspec(specs, None)
    }

    pub fn run_all(&self) -> SuiteResult {
        let report = self.root.join("tmp/rspec-report.json");
        let _ = fs::remove_file(&report);
        let exit_code = self.rspec(&[], Some(&report));
        let parsed: serde_json::Value = fs::read_to_string(&report)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_else(|| serde_json::json!({ "examples": [] }));
        let mut failed: Vec<String> = parsed["examples"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|example| example["status"] == "failed")
            .map(|example| {
                example["file_path"]
                    .as_str()
                    .unwrap()
                    .trim_start_matches("./")
                    .to_string()
            })
            .collect();
        failed.sort();
        failed.dedup();
        SuiteResult { failed, exit_code }
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        databases("drop", &self.databases);
    }
}
