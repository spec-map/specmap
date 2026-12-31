use crate::registry_files::{candidate_files, files_matching};
use specmap_config::Config;
use specmap_core::glob::matches_any;
use specmap_core::inventory::diff_inventories;
use specmap_core::registry::Mentions;
use specmap_core::routes::builds_urls;
use specmap_core::selection::RouteHit;
use specmap_core::types::{Inventory, TestMap};
use std::path::Path;

pub fn route_hit(
    root: &Path,
    config: &Config,
    test_map: Option<&TestMap>,
    inventory: &Inventory,
) -> Option<RouteHit> {
    let test_map = test_map?;
    if config.route_files.is_empty() {
        return None;
    }
    let mut files: Vec<String> = diff_inventories(&test_map.inventory, inventory)
        .into_iter()
        .filter(|file| matches_any(file, &config.route_files))
        .collect();
    files.sort();
    if files.is_empty() {
        return None;
    }
    let others: Vec<String> = candidate_files(test_map)
        .into_iter()
        .filter(|candidate| !files.contains(candidate))
        .collect();
    let mentions: Mentions = Box::new(builds_urls);
    let mentioning = files_matching(root, &others, &mentions);
    Some(RouteHit { files, mentioning })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn there_is_no_hit_without_a_map() {
        let root = tempfile::tempdir().unwrap();
        let config = Config {
            route_files: vec!["config/routes.rb".to_string()],
            ..Config::default()
        };
        assert_eq!(
            route_hit(root.path(), &config, None, &Inventory::new()),
            None
        );
    }
}
