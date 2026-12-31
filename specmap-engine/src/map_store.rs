use anyhow::{Context, Result};
use serde::Serialize;
use serde::de::DeserializeOwned;
use specmap_config::STATE_DIR;
use specmap_core::types::{
    FileLists, HistoryEntry, Inventory, MAP_VERSION, MapCounts, MapDetails, MapMeta, Registries,
    TestMap,
};
use std::collections::BTreeSet;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

const META_FILE: &str = "meta.json";
const LEGACY: [&str; 2] = ["baseline", "baseline.json"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapRead {
    pub test_map: Option<TestMap>,
    pub reason: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedWrite {
    pub path: String,
    pub exists: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SavePlan {
    pub writes: Vec<PlannedWrite>,
    pub removes: Vec<String>,
}

pub fn map_path(root: &Path) -> PathBuf {
    root.join(STATE_DIR).join("map")
}

pub fn traces_path(root: &Path) -> PathBuf {
    root.join(STATE_DIR).join("traces")
}

fn is_leftover(name: &str) -> bool {
    ["map", "baseline"].iter().any(|prefix| {
        ["tmp", "old"]
            .iter()
            .any(|kind| name.starts_with(&format!("{prefix}.{kind}-")))
    })
}

fn counts_of(test_map: &TestMap) -> MapCounts {
    MapCounts {
        fingerprints: test_map.inventory.len(),
        boot_files: test_map.root.len(),
        dependencies: test_map.specs.len(),
        indirect_dependencies: test_map.indirect_dependencies.len(),
        failed: test_map.failed.len(),
        registries: test_map.registries.len(),
    }
}

fn write_json<T: Serialize + ?Sized>(path: &Path, value: &T) -> Result<()> {
    let mut text = serde_json::to_string_pretty(value)?;
    text.push('\n');
    fs::write(path, text).with_context(|| format!("could not write {}", path.display()))
}

fn read_section<T: DeserializeOwned>(dir: &Path, name: &str) -> Result<T, String> {
    let text = match fs::read_to_string(dir.join(format!("{name}.json"))) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => {
            return Err(format!("{name}.json is missing"));
        }
        Err(error) => return Err(error.to_string()),
    };
    let value: serde_json::Value =
        serde_json::from_str(&text).map_err(|_| format!("{name}.json is not valid JSON"))?;
    serde_json::from_value(value).map_err(|_| format!("{name}.json has an unexpected shape"))
}

struct Sections {
    inventory: Inventory,
    root: Vec<String>,
    specs: FileLists,
    indirect_dependencies: FileLists,
    failed: Vec<String>,
    registries: Registries,
}

fn mismatched_count(actual: &MapCounts, recorded: &serde_json::Value) -> Option<String> {
    let checks = [
        ("fingerprints", actual.fingerprints),
        ("boot-files", actual.boot_files),
        ("dependencies", actual.dependencies),
        ("indirect-dependencies", actual.indirect_dependencies),
        ("failed", actual.failed),
        ("registries", actual.registries),
    ];
    checks.iter().find_map(|(name, count)| {
        let recorded_count = recorded.get(*name).and_then(serde_json::Value::as_u64);
        (recorded_count != Some(*count as u64)).then(|| {
            let shown = recorded_count.map_or("undefined".to_string(), |value| value.to_string());
            format!("{name}.json has {count} entries, meta.json counts {shown}")
        })
    })
}

fn read_map_or_reason(root: &Path) -> Result<TestMap, String> {
    let dir = map_path(root);
    let meta_value: serde_json::Value = read_section(&dir, "meta")?;
    let version = meta_value
        .get("version")
        .and_then(serde_json::Value::as_u64);
    if version != Some(MAP_VERSION as u64) {
        let shown = meta_value
            .get("version")
            .map_or("undefined".to_string(), |value| value.to_string());
        return Err(format!("meta.json version {shown}, expected {MAP_VERSION}"));
    }
    let history: Vec<HistoryEntry> = match meta_value.get("history") {
        Some(history) if history.is_array() => serde_json::from_value(history.clone())
            .map_err(|_| "meta.json history has an unexpected shape".to_string())?,
        _ => return Err("meta.json history is not a list".to_string()),
    };
    let sections = Sections {
        inventory: read_section(&dir, "fingerprints")?,
        root: read_section(&dir, "boot-files")?,
        specs: read_section(&dir, "dependencies")?,
        indirect_dependencies: read_section(&dir, "indirect-dependencies")?,
        failed: read_section(&dir, "failed")?,
        registries: read_section(&dir, "registries")?,
    };
    let text_of = |key: &str| {
        meta_value
            .get(key)
            .and_then(serde_json::Value::as_str)
            .map(str::to_string)
    };
    let test_map = TestMap {
        version: MAP_VERSION,
        created_at: text_of("createdAt").unwrap_or_default(),
        ruby_version: text_of("rubyVersion"),
        inventory: sections.inventory,
        root: sections.root,
        specs: sections.specs,
        indirect_dependencies: sections.indirect_dependencies,
        failed: sections.failed,
        registries: sections.registries,
        history,
    };
    let recorded = meta_value
        .get("counts")
        .cloned()
        .unwrap_or(serde_json::Value::Null);
    match mismatched_count(&counts_of(&test_map), &recorded) {
        Some(reason) => Err(reason),
        None => Ok(test_map),
    }
}

pub fn read_map(root: &Path) -> MapRead {
    match read_map_or_reason(root) {
        Ok(test_map) => MapRead {
            test_map: Some(test_map),
            reason: None,
        },
        Err(reason) => MapRead {
            test_map: None,
            reason: Some(reason),
        },
    }
}

pub fn load_map(root: &Path) -> Option<TestMap> {
    read_map(root).test_map
}

fn directory_names(dir: &Path) -> Result<Vec<String>> {
    match fs::read_dir(dir) {
        Ok(entries) => Ok(entries
            .filter_map(|entry| entry.ok())
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .collect()),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(vec![]),
        Err(error) => Err(error.into()),
    }
}

fn remove_path(path: &Path) -> Result<()> {
    let result = match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_dir() => fs::remove_dir_all(path),
        Ok(_) => fs::remove_file(path),
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
        Err(error) => Err(error),
    };
    result.with_context(|| format!("could not remove {}", path.display()))
}

fn remove_leftovers(state_root: &Path) -> Result<()> {
    for name in directory_names(state_root)? {
        if is_leftover(&name) {
            remove_path(&state_root.join(name))?;
        }
    }
    Ok(())
}

pub fn save_map(root: &Path, test_map: &TestMap, details: &MapDetails) -> Result<()> {
    let state_root = root.join(STATE_DIR);
    let dir = map_path(root);
    let pid = std::process::id();
    let staging = state_root.join(format!("map.tmp-{pid}"));
    let retired = state_root.join(format!("map.old-{pid}"));
    let meta = MapMeta {
        version: MAP_VERSION,
        created_at: test_map.created_at.clone(),
        tool_version: details.tool_version.clone(),
        ruby_version: details.ruby_version.clone(),
        commit: details.commit.clone(),
        counts: counts_of(test_map),
        history: test_map.history.clone(),
    };

    fs::create_dir_all(&state_root)?;
    remove_leftovers(&state_root)?;
    fs::create_dir_all(&staging)?;
    write_json(&staging.join(META_FILE), &meta)?;
    write_json(&staging.join("fingerprints.json"), &test_map.inventory)?;
    write_json(&staging.join("boot-files.json"), &test_map.root)?;
    write_json(&staging.join("dependencies.json"), &test_map.specs)?;
    write_json(
        &staging.join("indirect-dependencies.json"),
        &test_map.indirect_dependencies,
    )?;
    write_json(&staging.join("failed.json"), &test_map.failed)?;
    write_json(&staging.join("registries.json"), &test_map.registries)?;
    match fs::rename(&dir, &retired) {
        Ok(()) => {}
        Err(error) if error.kind() == ErrorKind::NotFound => {}
        Err(error) => return Err(error.into()),
    }
    fs::rename(&staging, &dir)?;
    remove_path(&retired)?;
    for name in LEGACY {
        remove_path(&state_root.join(name))?;
    }
    Ok(())
}

fn from_root(root: &Path, path: &Path, directory: bool) -> String {
    let relative = path
        .strip_prefix(root)
        .unwrap_or(path)
        .components()
        .map(|part| part.as_os_str().to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("/");
    if directory {
        format!("{relative}/")
    } else {
        relative
    }
}

pub fn plan_save(root: &Path) -> Result<SavePlan> {
    let state_root = root.join(STATE_DIR);
    let present: BTreeSet<String> = directory_names(&state_root)?.into_iter().collect();
    let writes = [map_path(root), traces_path(root)]
        .iter()
        .map(|path| PlannedWrite {
            path: from_root(root, path, true),
            exists: path
                .strip_prefix(&state_root)
                .ok()
                .and_then(|name| name.to_str())
                .is_some_and(|name| present.contains(name)),
        })
        .collect();
    let removes = present
        .iter()
        .filter(|name| is_leftover(name) || LEGACY.contains(&name.as_str()))
        .map(|name| {
            let path = state_root.join(name);
            Ok(from_root(root, &path, fs::metadata(&path)?.is_dir()))
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(SavePlan { writes, removes })
}

#[cfg(test)]
mod tests {
    use super::*;
    use specmap_core::types::{HistoryCommand, RegistrySnapshot};
    use std::collections::BTreeMap;

    fn lists(entries: &[(&str, &[&str])]) -> FileLists {
        entries
            .iter()
            .map(|(key, values)| {
                (
                    key.to_string(),
                    values.iter().map(|value| value.to_string()).collect(),
                )
            })
            .collect()
    }

    fn strings(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    fn sample_map() -> TestMap {
        let snapshot: RegistrySnapshot = lists(&[
            ("FLAG_A", &["FLAG_A = :flag_a,"]),
            ("", &["module Flags", "end"]),
        ]);
        TestMap {
            version: 8,
            created_at: "2026-11-21T10:00:00.000Z".to_string(),
            ruby_version: Some("4.0.10".to_string()),
            inventory: [("a.rb", "h1"), ("b.rb", "h2"), ("spec/a_spec.rb", "h3")]
                .iter()
                .map(|(key, value)| (key.to_string(), value.to_string()))
                .collect(),
            root: strings(&["boot.rb"]),
            specs: lists(&[("spec/a_spec.rb", &["a.rb", "spec/a_spec.rb"])]),
            indirect_dependencies: lists(&[("a.rb", &["data.yml"])]),
            failed: strings(&["spec/b_spec.rb"]),
            registries: BTreeMap::from([("lib/flags.rb".to_string(), snapshot)]),
            history: vec![
                HistoryEntry {
                    at: "2026-11-20T09:00:00.000Z".to_string(),
                    command: HistoryCommand::Record,
                    commit: Some("abc000".to_string()),
                    full: true,
                    ran: 2,
                    failed: 1,
                },
                HistoryEntry {
                    at: "2026-11-21T10:00:00.000Z".to_string(),
                    command: HistoryCommand::Run,
                    commit: Some("abc123".to_string()),
                    full: false,
                    ran: 1,
                    failed: 0,
                },
            ],
        }
    }

    fn sample_details() -> MapDetails {
        MapDetails {
            tool_version: "0.1.0".to_string(),
            ruby_version: Some("4.0.10".to_string()),
            commit: Some("abc123".to_string()),
        }
    }

    fn saved() -> tempfile::TempDir {
        let root = tempfile::tempdir().unwrap();
        save_map(root.path(), &sample_map(), &sample_details()).unwrap();
        root
    }

    fn read_json(path: &Path) -> serde_json::Value {
        serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap()
    }

    fn rewrite(root: &Path, file: &str, edit: impl FnOnce(&mut serde_json::Value)) {
        let path = map_path(root).join(file);
        let mut value = read_json(&path);
        edit(&mut value);
        fs::write(path, serde_json::to_string(&value).unwrap()).unwrap();
    }

    fn state_entries(root: &Path) -> Vec<String> {
        let mut names = directory_names(&root.join(STATE_DIR)).unwrap();
        names.sort();
        names
    }

    #[test]
    fn writes_meta_and_one_file_per_section() {
        let root = saved();
        let mut names = directory_names(&map_path(root.path())).unwrap();
        names.sort();
        assert_eq!(
            names,
            strings(&[
                "boot-files.json",
                "dependencies.json",
                "failed.json",
                "fingerprints.json",
                "indirect-dependencies.json",
                "meta.json",
                "registries.json",
            ])
        );
    }

    #[test]
    fn loads_the_same_map_back() {
        let root = saved();
        assert_eq!(load_map(root.path()), Some(sample_map()));
    }

    #[test]
    fn writes_json_with_two_space_indent_and_a_trailing_newline() {
        let root = saved();
        let text = fs::read_to_string(map_path(root.path()).join("boot-files.json")).unwrap();
        assert_eq!(text, "[\n  \"boot.rb\"\n]\n");
    }

    #[test]
    fn records_the_facts_about_the_run_in_meta() {
        let root = saved();
        let meta = read_json(&map_path(root.path()).join("meta.json"));
        assert_eq!(
            meta,
            serde_json::json!({
                "version": 8,
                "createdAt": "2026-11-21T10:00:00.000Z",
                "toolVersion": "0.1.0",
                "rubyVersion": "4.0.10",
                "commit": "abc123",
                "counts": {
                    "fingerprints": 3,
                    "boot-files": 1,
                    "dependencies": 1,
                    "indirect-dependencies": 1,
                    "failed": 1,
                    "registries": 1
                },
                "history": serde_json::to_value(&sample_map().history).unwrap()
            })
        );
    }

    #[test]
    fn keeps_a_missing_ruby_version_and_commit_as_null() {
        let root = tempfile::tempdir().unwrap();
        let details = MapDetails {
            tool_version: "0.1.0".to_string(),
            ruby_version: None,
            commit: None,
        };
        save_map(root.path(), &sample_map(), &details).unwrap();
        let meta = read_json(&map_path(root.path()).join("meta.json"));
        assert_eq!(
            (&meta["rubyVersion"], &meta["commit"]),
            (&serde_json::Value::Null, &serde_json::Value::Null)
        );
    }

    #[test]
    fn is_no_map_when_nothing_was_written() {
        let root = tempfile::tempdir().unwrap();
        assert_eq!(load_map(root.path()), None);
    }

    #[test]
    fn is_no_map_for_a_version_6_map() {
        let root = saved();
        rewrite(root.path(), "meta.json", |meta| meta["version"] = 6.into());
        assert_eq!(load_map(root.path()), None);
    }

    #[test]
    fn is_no_map_for_a_version_5_map_without_history() {
        let root = saved();
        rewrite(root.path(), "meta.json", |meta| {
            meta.as_object_mut().unwrap().remove("history");
            meta["version"] = 5.into();
        });
        assert_eq!(load_map(root.path()), None);
    }

    #[test]
    fn is_no_map_when_the_history_is_not_a_list() {
        let root = saved();
        rewrite(root.path(), "meta.json", |meta| {
            meta["history"] = serde_json::json!({})
        });
        assert_eq!(load_map(root.path()), None);
    }

    #[test]
    fn is_no_map_for_a_version_other_than_8() {
        let root = saved();
        rewrite(root.path(), "meta.json", |meta| meta["version"] = 2.into());
        assert_eq!(load_map(root.path()), None);
    }

    #[test]
    fn drops_a_leftover_edges_file_on_the_next_save() {
        let root = saved();
        fs::write(map_path(root.path()).join("edges.json"), "{}").unwrap();
        save_map(root.path(), &sample_map(), &sample_details()).unwrap();
        assert!(!map_path(root.path()).join("edges.json").exists());
    }

    #[test]
    fn is_no_map_for_a_version_7_map() {
        let root = saved();
        rewrite(root.path(), "meta.json", |meta| meta["version"] = 7.into());
        assert_eq!(load_map(root.path()), None);
    }

    #[test]
    fn is_no_map_for_a_version_4_map() {
        let root = saved();
        rewrite(root.path(), "meta.json", |meta| meta["version"] = 4.into());
        assert_eq!(load_map(root.path()), None);
    }

    #[test]
    fn is_no_map_for_a_version_3_map() {
        let root = saved();
        rewrite(root.path(), "meta.json", |meta| meta["version"] = 3.into());
        assert_eq!(load_map(root.path()), None);
    }

    #[test]
    fn is_no_map_when_a_data_file_is_missing() {
        let root = saved();
        fs::remove_file(map_path(root.path()).join("dependencies.json")).unwrap();
        assert_eq!(load_map(root.path()), None);
    }

    #[test]
    fn is_no_map_when_a_file_is_not_valid_json() {
        let root = saved();
        fs::write(
            map_path(root.path()).join("indirect-dependencies.json"),
            "{\"a.rb\": [",
        )
        .unwrap();
        assert_eq!(load_map(root.path()), None);
    }

    #[test]
    fn is_no_map_when_a_file_no_longer_matches_the_counts() {
        let root = saved();
        rewrite(root.path(), "dependencies.json", |specs| {
            specs["spec/extra_spec.rb"] = serde_json::json!(["x.rb"])
        });
        assert_eq!(load_map(root.path()), None);
    }

    #[test]
    fn is_no_map_when_a_section_has_the_wrong_shape() {
        let root = saved();
        fs::write(
            map_path(root.path()).join("boot-files.json"),
            "{\"boot.rb\": true}",
        )
        .unwrap();
        assert_eq!(load_map(root.path()), None);
    }

    #[test]
    fn does_not_read_the_baseline_directory_of_earlier_versions() {
        let root = tempfile::tempdir().unwrap();
        let baseline = root.path().join(STATE_DIR).join("baseline");
        fs::create_dir_all(&baseline).unwrap();
        fs::write(
            baseline.join("meta.json"),
            "{\"version\": 8, \"history\": []}",
        )
        .unwrap();
        assert_eq!(load_map(root.path()), None);
    }

    #[test]
    fn does_not_read_the_single_file_baseline_of_earlier_versions() {
        let root = tempfile::tempdir().unwrap();
        fs::create_dir_all(root.path().join(STATE_DIR)).unwrap();
        fs::write(
            root.path().join(STATE_DIR).join("baseline.json"),
            "{\"version\": 2}",
        )
        .unwrap();
        assert_eq!(load_map(root.path()), None);
    }

    #[test]
    fn removes_the_baselines_of_earlier_versions_when_it_saves() {
        let root = tempfile::tempdir().unwrap();
        let state = root.path().join(STATE_DIR);
        fs::create_dir_all(state.join("baseline")).unwrap();
        fs::write(state.join("baseline").join("meta.json"), "{}").unwrap();
        fs::create_dir(state.join("baseline.tmp-99999")).unwrap();
        fs::write(state.join("baseline.json"), "{}").unwrap();
        save_map(root.path(), &sample_map(), &sample_details()).unwrap();
        assert_eq!(state_entries(root.path()), strings(&["map"]));
    }

    #[test]
    fn replaces_an_existing_map() {
        let root = saved();
        let next = TestMap {
            root: strings(&["boot.rb", "other.rb"]),
            failed: vec![],
            ..sample_map()
        };
        save_map(root.path(), &next, &sample_details()).unwrap();
        assert_eq!(load_map(root.path()), Some(next));
    }

    #[test]
    fn leaves_no_staging_directories_behind() {
        let root = saved();
        let state = root.path().join(STATE_DIR);
        fs::create_dir(state.join("map.tmp-99999")).unwrap();
        fs::create_dir(state.join("map.old-99999")).unwrap();
        save_map(root.path(), &sample_map(), &sample_details()).unwrap();
        assert_eq!(state_entries(root.path()), strings(&["map"]));
    }

    #[test]
    fn plans_to_create_the_map_and_traces_when_nothing_was_saved_yet() {
        let root = tempfile::tempdir().unwrap();
        assert_eq!(
            plan_save(root.path()).unwrap(),
            SavePlan {
                writes: vec![
                    PlannedWrite {
                        path: ".specmap/map/".to_string(),
                        exists: false
                    },
                    PlannedWrite {
                        path: ".specmap/traces/".to_string(),
                        exists: false
                    },
                ],
                removes: vec![],
            }
        );
    }

    #[test]
    fn planning_writes_nothing() {
        let root = tempfile::tempdir().unwrap();
        plan_save(root.path()).unwrap();
        assert_eq!(state_entries(root.path()), Vec::<String>::new());
    }

    fn crowded_state() -> tempfile::TempDir {
        let root = saved();
        let state = root.path().join(STATE_DIR);
        fs::create_dir(state.join("traces")).unwrap();
        fs::create_dir(state.join("baseline")).unwrap();
        fs::write(state.join("baseline.json"), "{}").unwrap();
        fs::create_dir(state.join("map.tmp-1")).unwrap();
        fs::create_dir(state.join("baseline.old-2")).unwrap();
        fs::write(state.join("notes.txt"), "kept").unwrap();
        root
    }

    #[test]
    fn plans_to_replace_what_is_there_and_to_delete_the_leftovers() {
        let root = crowded_state();
        assert_eq!(
            plan_save(root.path()).unwrap(),
            SavePlan {
                writes: vec![
                    PlannedWrite {
                        path: ".specmap/map/".to_string(),
                        exists: true
                    },
                    PlannedWrite {
                        path: ".specmap/traces/".to_string(),
                        exists: true
                    },
                ],
                removes: strings(&[
                    ".specmap/baseline/",
                    ".specmap/baseline.json",
                    ".specmap/baseline.old-2/",
                    ".specmap/map.tmp-1/",
                ]),
            }
        );
    }

    #[test]
    fn plans_to_delete_exactly_what_saving_deletes() {
        let root = crowded_state();
        let plan = plan_save(root.path()).unwrap();
        let before = state_entries(root.path());
        save_map(root.path(), &sample_map(), &sample_details()).unwrap();
        let after = state_entries(root.path());
        let deleted: Vec<String> = before
            .into_iter()
            .filter(|name| !after.contains(name))
            .collect();
        let planned: Vec<String> = plan
            .removes
            .iter()
            .map(|path| {
                path.trim_start_matches(".specmap/")
                    .trim_end_matches('/')
                    .to_string()
            })
            .collect();
        assert_eq!(deleted, planned);
    }

    #[test]
    fn read_map_returns_the_map_and_no_reason_when_it_loads() {
        let root = saved();
        assert_eq!(
            read_map(root.path()),
            MapRead {
                test_map: Some(sample_map()),
                reason: None
            }
        );
    }

    fn reason(root: &Path) -> String {
        read_map(root).reason.unwrap()
    }

    #[test]
    fn names_the_reason_when_meta_is_missing() {
        let root = tempfile::tempdir().unwrap();
        assert_eq!(reason(root.path()), "meta.json is missing");
    }

    #[test]
    fn names_the_reason_when_the_version_differs() {
        let root = saved();
        rewrite(root.path(), "meta.json", |meta| meta["version"] = 6.into());
        assert_eq!(reason(root.path()), "meta.json version 6, expected 8");
    }

    #[test]
    fn names_the_reason_when_the_history_is_not_a_list() {
        let root = saved();
        rewrite(root.path(), "meta.json", |meta| {
            meta["history"] = serde_json::json!({})
        });
        assert_eq!(reason(root.path()), "meta.json history is not a list");
    }

    #[test]
    fn names_the_reason_when_a_data_file_is_missing() {
        let root = saved();
        fs::remove_file(map_path(root.path()).join("indirect-dependencies.json")).unwrap();
        assert_eq!(reason(root.path()), "indirect-dependencies.json is missing");
    }

    #[test]
    fn names_the_reason_when_a_file_is_not_valid_json() {
        let root = saved();
        fs::write(
            map_path(root.path()).join("indirect-dependencies.json"),
            "{\"a.rb\": [",
        )
        .unwrap();
        assert_eq!(
            reason(root.path()),
            "indirect-dependencies.json is not valid JSON"
        );
    }

    #[test]
    fn names_the_reason_when_a_count_no_longer_matches() {
        let root = saved();
        fs::write(map_path(root.path()).join("failed.json"), "[]").unwrap();
        assert_eq!(
            reason(root.path()),
            "failed.json has 0 entries, meta.json counts 1"
        );
    }
}
