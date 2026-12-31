use rayon::prelude::*;
use specmap_config::Config;
use specmap_core::glob::matches_any;
use specmap_core::inventory::diff_inventories;
use specmap_core::registry::{Mentions, diff_registry, mention_matcher, parse_registry};
use specmap_core::selection::RegistryHit;
use specmap_core::test_map::files_in_map;
use specmap_core::types::{Inventory, Registries, TestMap};
use std::collections::BTreeSet;
use std::path::Path;

const BATCH: usize = 64;

pub(crate) fn read_text(root: &Path, file: &str) -> Option<String> {
    std::fs::read_to_string(root.join(file)).ok()
}

pub fn files_matching(root: &Path, files: &[String], mentions: &Mentions) -> Vec<String> {
    let mut matching = Vec::new();
    for batch in files.chunks(BATCH) {
        let texts: Vec<Option<String>> =
            batch.par_iter().map(|file| read_text(root, file)).collect();
        for (file, text) in batch.iter().zip(texts) {
            if text.is_some_and(|text| mentions(&text)) {
                matching.push(file.clone());
            }
        }
    }
    matching.sort();
    matching
}

pub fn snapshot_registries(root: &Path, config: &Config, inventory: &Inventory) -> Registries {
    inventory
        .keys()
        .filter(|file| matches_any(file, &config.constant_registries))
        .filter_map(|file| read_text(root, file).map(|text| (file.clone(), parse_registry(&text))))
        .collect()
}

pub(crate) fn candidate_files(test_map: &TestMap) -> Vec<String> {
    let mut seen = BTreeSet::new();
    files_in_map(test_map)
        .into_iter()
        .chain(test_map.specs.keys().cloned())
        .filter(|file| seen.insert(file.clone()))
        .collect()
}

pub fn registry_hits(
    root: &Path,
    config: &Config,
    test_map: Option<&TestMap>,
    inventory: &Inventory,
) -> Vec<RegistryHit> {
    let Some(test_map) = test_map else {
        return vec![];
    };
    if config.constant_registries.is_empty() {
        return vec![];
    }
    let changed: Vec<String> = diff_inventories(&test_map.inventory, inventory)
        .into_iter()
        .filter(|file| matches_any(file, &config.constant_registries))
        .collect();
    if changed.is_empty() {
        return vec![];
    }
    let candidates = candidate_files(test_map);
    let mut hits = Vec::new();
    for file in changed {
        let Some(before) = test_map.registries.get(&file) else {
            continue;
        };
        let Some(text) = read_text(root, &file) else {
            continue;
        };
        let change = diff_registry(before, &parse_registry(&text));
        if change.structural {
            continue;
        }
        let others: Vec<String> = candidates
            .iter()
            .filter(|candidate| **candidate != file)
            .cloned()
            .collect();
        let mentioning = match mention_matcher(&change) {
            Some(mentions) => files_matching(root, &others, &mentions),
            None => vec![],
        };
        let constants = change
            .constants
            .iter()
            .chain(change.containers.iter())
            .cloned()
            .collect();
        hits.push(RegistryHit {
            file,
            constants,
            mentioning,
        });
    }
    hits
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn write(root: &Path, file: &str, text: &str) {
        let path = root.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn strings(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    #[test]
    fn files_matching_lists_the_files_whose_text_matches_sorted() {
        let root = tempfile::tempdir().unwrap();
        write(root.path(), "b.rb", "needle");
        write(root.path(), "a.rb", "needle here");
        write(root.path(), "c.rb", "nothing");
        let mentions: Mentions = Box::new(|text| text.contains("needle"));
        assert_eq!(
            files_matching(
                root.path(),
                &strings(&["b.rb", "a.rb", "c.rb", "missing.rb"]),
                &mentions
            ),
            strings(&["a.rb", "b.rb"])
        );
    }

    #[test]
    fn snapshot_registries_parses_only_the_files_the_registry_globs_match() {
        let root = tempfile::tempdir().unwrap();
        write(root.path(), "lib/flags.rb", "FLAG_A = :a\n");
        write(root.path(), "lib/other.rb", "OTHER = 1\n");
        let config = Config {
            constant_registries: strings(&["lib/flags.rb"]),
            ..Config::default()
        };
        let inventory: Inventory = [("lib/flags.rb", "h"), ("lib/other.rb", "h")]
            .iter()
            .map(|(key, value)| (key.to_string(), value.to_string()))
            .collect();
        let snapshots = snapshot_registries(root.path(), &config, &inventory);
        assert_eq!(
            snapshots.keys().cloned().collect::<Vec<_>>(),
            strings(&["lib/flags.rb"])
        );
    }

    #[test]
    fn registry_hits_is_empty_without_a_map() {
        let root = tempfile::tempdir().unwrap();
        let config = Config {
            constant_registries: strings(&["lib/flags.rb"]),
            ..Config::default()
        };
        assert_eq!(
            registry_hits(root.path(), &config, None, &Inventory::new()),
            vec![]
        );
    }
}
