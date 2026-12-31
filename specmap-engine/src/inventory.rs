use crate::git::list_files;
use anyhow::Result;
use rayon::prelude::*;
use sha2::{Digest, Sha256};
use specmap_config::{CONFIG_FILE, Config, STATE_DIR};
use specmap_core::glob::matches_any;
use specmap_core::ignored::is_ignored;
use specmap_core::types::Inventory;
use std::collections::BTreeSet;
use std::path::Path;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InventoryStats {
    pub listed: usize,
    pub ignored: usize,
    pub state: usize,
    pub traced: usize,
    pub hashed: usize,
}

fn hash_file(path: &Path) -> Option<String> {
    let bytes = std::fs::read(path).ok()?;
    Some(
        Sha256::digest(bytes)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect(),
    )
}

fn in_state_dir(file: &str) -> bool {
    file != CONFIG_FILE && matches_any(file, &[format!("{STATE_DIR}/**")])
}

fn excluded(config: &Config, file: &str) -> bool {
    is_ignored(file, config) || in_state_dir(file)
}

fn hash_files(root: &Path, files: &[String]) -> Inventory {
    files
        .par_iter()
        .filter_map(|file| hash_file(&root.join(file)).map(|hash| (file.clone(), hash)))
        .collect::<Vec<_>>()
        .into_iter()
        .collect()
}

pub fn build_inventory_with_stats(
    root: &Path,
    config: &Config,
    also_track: &[String],
) -> Result<(Inventory, InventoryStats)> {
    let listed = list_files(root)?;
    let listed_set: BTreeSet<&String> = listed.iter().collect();
    let traced: Vec<String> = also_track
        .iter()
        .filter(|file| !listed_set.contains(file))
        .cloned()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let mut candidates: Vec<String> = Vec::new();
    let mut seen: BTreeSet<String> = BTreeSet::new();
    for file in listed
        .iter()
        .chain(traced.iter())
        .map(String::as_str)
        .chain([CONFIG_FILE])
    {
        if seen.insert(file.to_string()) {
            candidates.push(file.to_string());
        }
    }
    let state = candidates.iter().filter(|file| in_state_dir(file)).count();
    let files: Vec<String> = candidates
        .iter()
        .filter(|file| !excluded(config, file))
        .cloned()
        .collect();
    let inventory = hash_files(root, &files);
    let stats = InventoryStats {
        listed: listed.len(),
        ignored: candidates.len() - files.len() - state,
        state,
        traced: traced.len(),
        hashed: inventory.len(),
    };
    Ok((inventory, stats))
}

pub fn build_inventory(root: &Path, config: &Config, also_track: &[String]) -> Result<Inventory> {
    Ok(build_inventory_with_stats(root, config, also_track)?.0)
}

pub fn add_missing(
    root: &Path,
    config: &Config,
    inventory: Inventory,
    files: &[String],
) -> Result<Inventory> {
    let missing: Vec<String> = files
        .iter()
        .filter(|file| !inventory.contains_key(*file) && !excluded(config, file))
        .cloned()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let mut next = inventory;
    next.extend(hash_files(root, &missing));
    Ok(next)
}

#[cfg(test)]
mod tests {
    use super::*;
    use specmap_core::inventory::diff_inventories;
    use std::fs;
    use std::process::Command;

    struct Repo {
        dir: tempfile::TempDir,
    }

    impl Repo {
        fn new() -> Self {
            let dir = tempfile::tempdir().unwrap();
            Command::new("git")
                .args(["init", "-q"])
                .current_dir(dir.path())
                .output()
                .unwrap();
            let repo = Self { dir };
            repo.write(".gitignore", "secret.yml\nvendor/\n");
            repo.write("app.rb", "a");
            repo.write("secret.yml", "one");
            repo.write("vendor/gem.rb", "g");
            repo
        }

        fn root(&self) -> &Path {
            self.dir.path()
        }

        fn write(&self, file: &str, content: &str) {
            let path = self.root().join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, content).unwrap();
        }

        fn keys(&self, config: &Config, track: &[&str]) -> Vec<String> {
            let track: Vec<String> = track.iter().map(|file| file.to_string()).collect();
            build_inventory(self.root(), config, &track)
                .unwrap()
                .into_keys()
                .collect()
        }
    }

    fn strings(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    #[test]
    fn skips_gitignored_files_by_default() {
        let repo = Repo::new();
        assert_eq!(
            repo.keys(&Config::default(), &[]),
            strings(&[".gitignore", "app.rb"])
        );
    }

    #[test]
    fn honours_every_ignore_source_git_does() {
        let repo = Repo::new();
        repo.write("config/.gitignore", "local.yml\n");
        repo.write("config/local.yml", "l");
        repo.write("config/app.yml", "a");
        repo.write("lib/deep/.gitignore", "*.tmp\n");
        repo.write("lib/deep/scratch.tmp", "s");
        repo.write("lib/deep/code.rb", "c");
        repo.write("notes.txt", "n");
        repo.write(".git/info/exclude", "notes.txt\n");
        assert_eq!(
            repo.keys(&Config::default(), &[]),
            strings(&[
                ".gitignore",
                "app.rb",
                "config/.gitignore",
                "config/app.yml",
                "lib/deep/.gitignore",
                "lib/deep/code.rb",
            ])
        );
    }

    #[test]
    fn hashes_a_gitignored_file_it_is_asked_to_track() {
        let repo = Repo::new();
        assert!(
            repo.keys(&Config::default(), &["secret.yml"])
                .contains(&"secret.yml".to_string())
        );
    }

    #[test]
    fn a_file_that_can_no_longer_be_read_counts_as_changed() {
        use std::os::unix::fs::PermissionsExt;
        let repo = Repo::new();
        let before = build_inventory(repo.root(), &Config::default(), &[]).unwrap();
        let path = repo.root().join("app.rb");
        fs::set_permissions(&path, fs::Permissions::from_mode(0o000)).unwrap();
        let after = build_inventory(repo.root(), &Config::default(), &[]).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
        assert_eq!(diff_inventories(&before, &after), vec!["app.rb"]);
    }

    #[test]
    fn notices_when_a_tracked_gitignored_file_changes() {
        let repo = Repo::new();
        let track = strings(&["secret.yml"]);
        let before = build_inventory(repo.root(), &Config::default(), &track).unwrap();
        repo.write("secret.yml", "two");
        let changed = build_inventory(repo.root(), &Config::default(), &track).unwrap();
        assert_eq!(diff_inventories(&before, &changed), vec!["secret.yml"]);
    }

    #[test]
    fn notices_when_a_tracked_gitignored_file_disappears() {
        let repo = Repo::new();
        let track = strings(&["secret.yml"]);
        let before = build_inventory(repo.root(), &Config::default(), &track).unwrap();
        fs::remove_file(repo.root().join("secret.yml")).unwrap();
        let removed = build_inventory(repo.root(), &Config::default(), &track).unwrap();
        assert_eq!(diff_inventories(&before, &removed), vec!["secret.yml"]);
    }

    #[test]
    fn still_honours_the_ignore_globs_for_tracked_files() {
        let repo = Repo::new();
        assert!(
            !repo
                .keys(&Config::default(), &["vendor/gem.rb"])
                .contains(&"vendor/gem.rb".to_string())
        );
    }

    #[test]
    fn leaves_out_its_own_state_folder_though_git_does_not_ignore_it() {
        let repo = Repo::new();
        repo.write(".specmap/map/meta.json", "{}");
        repo.write(".specmap/traces/trace-1.json", "{}");
        assert_eq!(
            repo.keys(&Config::default(), &[]),
            strings(&[".gitignore", "app.rb"])
        );
    }

    #[test]
    fn add_missing_leaves_out_the_state_folder() {
        let repo = Repo::new();
        repo.write(".specmap/map/meta.json", "{}");
        let next = add_missing(
            repo.root(),
            &Config::default(),
            Inventory::new(),
            &strings(&[".specmap/map/meta.json", "app.rb"]),
        )
        .unwrap();
        assert_eq!(next.into_keys().collect::<Vec<_>>(), vec!["app.rb"]);
    }

    #[test]
    fn hashes_the_config_file_although_it_sits_in_the_state_folder() {
        let repo = Repo::new();
        repo.write(".specmap/specmap.yml", "env: {}\n");
        repo.write(".specmap/map/meta.json", "{}");
        assert!(
            repo.keys(&Config::default(), &[])
                .contains(&".specmap/specmap.yml".to_string())
        );
    }

    #[test]
    fn hashes_the_config_file_when_git_ignores_the_state_folder() {
        let repo = Repo::new();
        repo.write(".specmap/specmap.yml", "env: {}\n");
        repo.write(".specmap/map/meta.json", "{}");
        repo.write(".gitignore", "secret.yml\nvendor/\n.specmap\n");
        assert_eq!(
            repo.keys(&Config::default(), &[]),
            strings(&[".gitignore", ".specmap/specmap.yml", "app.rb"])
        );
    }

    #[test]
    fn notices_a_change_to_the_config_file() {
        let repo = Repo::new();
        repo.write(".specmap/specmap.yml", "env: {}\n");
        let before = build_inventory(repo.root(), &Config::default(), &[]).unwrap();
        repo.write(".specmap/specmap.yml", "env: { A: \"1\" }\n");
        let after = build_inventory(repo.root(), &Config::default(), &[]).unwrap();
        assert_eq!(
            diff_inventories(&before, &after),
            vec![".specmap/specmap.yml"]
        );
    }

    #[test]
    fn leaves_out_every_file_ignore_globs_matches_listed_or_traced() {
        let repo = Repo::new();
        repo.write("README.md", "r");
        repo.write("docs/guide.txt", "g");
        repo.write("log/test.log", "l");
        assert_eq!(
            repo.keys(&Config::default(), &["docs/guide.txt", "secret.yml"]),
            strings(&[".gitignore", "app.rb", "secret.yml"])
        );
    }

    #[test]
    fn add_missing_leaves_out_files_ignore_globs_matches() {
        let repo = Repo::new();
        repo.write("README.md", "r");
        let next = add_missing(
            repo.root(),
            &Config::default(),
            Inventory::new(),
            &strings(&["README.md", "app.rb"]),
        )
        .unwrap();
        assert_eq!(next.into_keys().collect::<Vec<_>>(), vec!["app.rb"]);
    }

    #[test]
    fn hashes_the_config_file_when_ignore_globs_names_the_folder() {
        let repo = Repo::new();
        repo.write(".specmap/specmap.yml", "env: {}\n");
        let config = Config {
            ignore_globs: strings(&[".specmap/**"]),
            ..Config::default()
        };
        assert!(
            repo.keys(&config, &[])
                .contains(&".specmap/specmap.yml".to_string())
        );
    }

    #[test]
    fn leaves_out_the_config_file_when_ignore_globs_names_it_exactly() {
        let repo = Repo::new();
        repo.write(".specmap/specmap.yml", "env: {}\n");
        let config = Config {
            ignore_globs: strings(&[".specmap/specmap.yml"]),
            ..Config::default()
        };
        assert!(
            !repo
                .keys(&config, &[])
                .contains(&".specmap/specmap.yml".to_string())
        );
    }

    #[test]
    fn ignores_tracked_files_that_do_not_exist() {
        let repo = Repo::new();
        assert!(
            !repo
                .keys(&Config::default(), &["missing.yml"])
                .contains(&"missing.yml".to_string())
        );
    }

    #[test]
    fn add_missing_keeps_the_hash_of_a_file_already_in_the_inventory() {
        let repo = Repo::new();
        let mut inventory = Inventory::new();
        inventory.insert("app.rb".to_string(), "old-hash".to_string());
        let next = add_missing(
            repo.root(),
            &Config::default(),
            inventory,
            &strings(&["app.rb", "secret.yml"]),
        )
        .unwrap();
        assert_eq!(next["app.rb"], "old-hash");
    }

    #[test]
    fn add_missing_adds_a_file_that_is_not_in_the_inventory_yet() {
        let repo = Repo::new();
        let next = add_missing(
            repo.root(),
            &Config::default(),
            Inventory::new(),
            &strings(&["secret.yml"]),
        )
        .unwrap();
        assert!(next.contains_key("secret.yml"));
    }

    #[test]
    fn counts_what_git_listed_what_each_exclusion_removed_and_what_the_traces_added() {
        let repo = Repo::new();
        repo.write("log/a.log", "l");
        repo.write(".specmap/map/meta.json", "{}");
        let config = Config {
            ignore_globs: strings(&["log/**"]),
            ..Config::default()
        };
        let (_, stats) =
            build_inventory_with_stats(repo.root(), &config, &strings(&["secret.yml"])).unwrap();
        assert_eq!(
            stats,
            InventoryStats {
                listed: 4,
                ignored: 1,
                state: 1,
                traced: 1,
                hashed: 3
            }
        );
    }

    #[test]
    fn the_inventory_of_the_counted_run_holds_what_was_hashed() {
        let repo = Repo::new();
        repo.write("log/a.log", "l");
        repo.write(".specmap/map/meta.json", "{}");
        let config = Config {
            ignore_globs: strings(&["log/**"]),
            ..Config::default()
        };
        let (inventory, _) =
            build_inventory_with_stats(repo.root(), &config, &strings(&["secret.yml"])).unwrap();
        assert_eq!(
            inventory.into_keys().collect::<Vec<_>>(),
            strings(&[".gitignore", "app.rb", "secret.yml"])
        );
    }
}
