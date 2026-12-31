use super::mutations::{Mutation, mutations_for};
use crate::{Sandbox, SandboxOptions};
use globset::{Glob, GlobSetBuilder};
use serde_json::Value;
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

const SKIP: [&str; 3] = [
    "lib/sql_functions_loader.rb",
    "app/helpers/**",
    "config/database.yml",
];

const TARGETS: [&str; 8] = [
    "app/**/*.rb",
    "lib/**/*.rb",
    "config/*.yml",
    "config/locales/*.yml",
    "app/views/**/*.erb",
    "config/routes.rb",
    "config/routes/*.rb",
    "spec/factories/**/*.rb",
];

const PRUNED: [&str; 6] = [".git", ".specmap", "vendor", "node_modules", "log", "tmp"];

struct Job {
    file: String,
    mutation: Mutation,
}

struct Outcome {
    killed: bool,
    escape: Option<String>,
    line: String,
}

fn globs(patterns: &[&str]) -> globset::GlobSet {
    let mut builder = GlobSetBuilder::new();
    for pattern in patterns {
        builder.add(Glob::new(pattern).unwrap());
    }
    builder.build().unwrap()
}

fn walk(root: &Path, dir: &Path, found: &mut Vec<String>) {
    for entry in fs::read_dir(dir).unwrap() {
        let entry = entry.unwrap();
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = entry.path();
        if entry.file_type().unwrap().is_dir() {
            if !PRUNED.contains(&name.as_str()) && !name.starts_with('.') {
                walk(root, &path, found);
            }
        } else if !name.starts_with('.') {
            let relative = path.strip_prefix(root).unwrap();
            found.push(relative.to_string_lossy().replace('\\', "/"));
        }
    }
}

fn targets_in(root: &Path) -> Vec<String> {
    let wanted = globs(&TARGETS);
    let skipped = globs(&SKIP);
    let mut files = Vec::new();
    walk(root, root, &mut files);
    files.retain(|file| wanted.is_match(file) && !skipped.is_match(file));
    files.sort();
    let only: Vec<String> = std::env::var("MUTATION_ONLY")
        .unwrap_or_default()
        .split(',')
        .filter(|part| !part.is_empty())
        .map(str::to_string)
        .collect();
    if only.is_empty() {
        return files;
    }
    files
        .into_iter()
        .filter(|file| only.iter().any(|part| file.contains(part)))
        .collect()
}

fn attempt(
    sandbox: &Sandbox,
    job: &Job,
    selection_of: &(dyn Fn(&Sandbox) -> Value + Sync),
) -> Option<Outcome> {
    let file = job.file.as_str();
    let original = sandbox.read(file);
    let mutated = (job.mutation.apply)(&original);
    if mutated == original {
        return None;
    }
    let change = || sandbox.write(file, &mutated);
    let (suite, selection) = sandbox.with(&[file], change, || {
        (sandbox.run_all(), selection_of(sandbox))
    });
    let failed = suite.failed;
    let selected: BTreeSet<String> = selection["selected"]
        .as_object()
        .unwrap()
        .keys()
        .cloned()
        .collect();
    let full = selection["full"].as_bool().unwrap();
    let missing: Vec<&String> = failed
        .iter()
        .filter(|spec| !selected.contains(*spec))
        .collect();
    let load_failure = suite.exit_code != 0 && failed.is_empty();
    let reproduced = if load_failure && !full {
        let specs: Vec<&str> = selected.iter().map(String::as_str).collect();
        sandbox.with(&[file], change, || sandbox.run_specs(&specs) != 0)
    } else {
        true
    };
    let name = job.mutation.name;
    let escape = (!missing.is_empty() || !reproduced).then(|| {
        let why = if missing.is_empty() {
            "load failure not reproduced by the selected specs".to_string()
        } else {
            format!(
                "missed {}",
                missing
                    .iter()
                    .map(|spec| spec.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        };
        format!("{file} [{name}]: {why}")
    });
    Some(Outcome {
        killed: !failed.is_empty() || load_failure,
        escape,
        line: format!(
            "{file} [{name}]: {} fail{}, {} selected{}",
            failed.len(),
            if load_failure { " (load error)" } else { "" },
            selected.len(),
            if full { " (full)" } else { "" }
        ),
    })
}

fn env_count(name: &str, default: usize) -> usize {
    std::env::var(name)
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(default)
}

fn create_sandboxes(count: usize, workers: usize) -> Vec<Sandbox> {
    std::thread::scope(|scope| {
        let handles: Vec<_> = (0..count)
            .map(|_| {
                scope.spawn(move || {
                    Sandbox::create(SandboxOptions {
                        workers,
                        ..Default::default()
                    })
                })
            })
            .collect();
        handles
            .into_iter()
            .map(|handle| handle.join().unwrap())
            .collect()
    })
}

fn in_pool(
    sandboxes: &[Sandbox],
    jobs: &[Job],
    selection_of: &(dyn Fn(&Sandbox) -> Value + Sync),
) -> Vec<Option<Outcome>> {
    let results: Vec<Mutex<Option<Outcome>>> = jobs.iter().map(|_| Mutex::new(None)).collect();
    let next = AtomicUsize::new(0);
    std::thread::scope(|scope| {
        for sandbox in sandboxes {
            scope.spawn(|| {
                loop {
                    let index = next.fetch_add(1, Ordering::SeqCst);
                    if index >= jobs.len() {
                        break;
                    }
                    *results[index].lock().unwrap() = attempt(sandbox, &jobs[index], selection_of);
                }
            });
        }
    });
    results
        .into_iter()
        .map(|slot| slot.into_inner().unwrap())
        .collect()
}

pub fn mutation_recall(
    after_create: impl FnOnce(&Sandbox),
    selection_of: impl Fn(&Sandbox) -> Value + Sync,
) {
    let workers = env_count("MUTATION_WORKERS", 1);
    let cpus = std::thread::available_parallelism().map_or(2, usize::from);
    let count = env_count("MUTATION_SANDBOXES", (cpus / 2).max(2));
    let sandboxes = create_sandboxes(count, workers);
    after_create(&sandboxes[0]);
    let targets = targets_in(&sandboxes[0].root);
    let jobs: Vec<Job> = targets
        .iter()
        .flat_map(|file| {
            mutations_for(file).into_iter().map(|mutation| Job {
                file: file.clone(),
                mutation,
            })
        })
        .collect();
    let outcomes = in_pool(&sandboxes, &jobs, &selection_of);
    let mut report = Vec::new();
    let mut escaped = Vec::new();
    let mut killed_files = BTreeSet::new();
    for (job, outcome) in jobs.iter().zip(&outcomes) {
        let Some(outcome) = outcome else { continue };
        report.push(outcome.line.clone());
        escaped.extend(outcome.escape.clone());
        if outcome.killed {
            killed_files.insert(job.file.clone());
        }
    }
    let never_killed: Vec<&String> = targets
        .iter()
        .filter(|file| !killed_files.contains(*file))
        .collect();
    println!("{}", report.join("\n"));
    println!(
        "files no mutation could make fail (suite or operator gap):\n{}",
        never_killed
            .iter()
            .map(|file| file.as_str())
            .collect::<Vec<_>>()
            .join("\n")
    );
    assert!(!killed_files.is_empty());
    assert_eq!(escaped, Vec::<String>::new());
}
