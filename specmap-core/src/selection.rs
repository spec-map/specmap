use crate::glob::matches_any;
use crate::ignored::is_ignored;
use crate::inventory::diff_inventories;
use crate::routes::handles_requests;
use crate::types::{Inventory, Selection, SelectionReason, TestMap};
use specmap_config::{CONFIG_FILE, Config};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

pub fn verdict(selection: &Selection, total: usize) -> String {
    if selection.selected.is_empty() {
        return format!("no affected specs (0 of {total})");
    }
    let why = selection
        .full_reason
        .as_ref()
        .filter(|_| selection.full)
        .map(|reason| format!(" ({reason})"))
        .unwrap_or_default();
    format!("running {} of {total} specs{why}", selection.selected.len())
}

pub fn run_order(selection: &Selection) -> Vec<String> {
    let mut ranked: Vec<(u8, &String)> = selection
        .selected
        .iter()
        .map(|(spec, reasons)| {
            let priority = reasons.iter().map(SelectionReason::priority).min();
            (priority.unwrap_or(u8::MAX), spec)
        })
        .collect();
    ranked.sort();
    ranked.into_iter().map(|(_, spec)| spec.clone()).collect()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RouteHit {
    pub files: Vec<String>,
    pub mentioning: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegistryHit {
    pub file: String,
    pub constants: Vec<String>,
    pub mentioning: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FullRunCheck {
    pub check: &'static str,
    pub fired: Option<String>,
}

#[derive(Debug, Clone)]
pub struct SelectInput<'a> {
    pub test_map: Option<&'a TestMap>,
    pub inventory: &'a Inventory,
    pub all_specs: &'a [String],
    pub config: &'a Config,
    pub ruby_version: Option<&'a str>,
    pub registries: &'a [RegistryHit],
    pub routes: Option<&'a RouteHit>,
    pub map_age_hours: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddedBootFile {
    pub file: String,
    pub folder: String,
    pub extension: String,
}

pub fn dependencies_of(spec: &str, test_map: &TestMap) -> BTreeSet<String> {
    let mut seen = BTreeSet::new();
    let mut queue: Vec<&String> = test_map
        .specs
        .get(spec)
        .map(|files| files.iter().collect())
        .unwrap_or_default();
    while let Some(file) = queue.pop() {
        if !seen.insert(file.clone()) {
            continue;
        }
        if let Some(next) = test_map.indirect_dependencies.get(file) {
            queue.extend(next.iter());
        }
    }
    seen
}

fn reaches_routes(spec: &str, dependencies: &BTreeSet<String>, routes: &RouteHit) -> bool {
    handles_requests(spec)
        || dependencies.iter().any(|file| handles_requests(file))
        || routes
            .mentioning
            .iter()
            .any(|file| file == spec || dependencies.contains(file))
}

pub fn full_run(all_specs: &[String], why: &str, changed_files: Vec<String>) -> Selection {
    Selection {
        full: true,
        full_reason: Some(why.to_string()),
        selected: all_specs
            .iter()
            .map(|spec| {
                (
                    spec.clone(),
                    vec![SelectionReason::FullRun {
                        why: why.to_string(),
                    }],
                )
            })
            .collect(),
        skipped: vec![],
        changed_files,
    }
}

pub fn ruby_mismatch(traced: Option<&str>, current: Option<&str>) -> Option<String> {
    match (traced, current) {
        (None, current) => Some(format!(
            "map does not record its Ruby (Ruby in use is {})",
            current.unwrap_or("unknown")
        )),
        (Some(traced), None) => Some(format!("Ruby in use is unknown (map traced with {traced})")),
        (Some(traced), Some(current)) if traced == current => None,
        (Some(traced), Some(current)) => Some(format!("Ruby changed: {traced} -> {current}")),
    }
}

pub fn changed_files_of(test_map: &TestMap, inventory: &Inventory, config: &Config) -> Vec<String> {
    diff_inventories(&test_map.inventory, inventory)
        .into_iter()
        .filter(|file| !is_ignored(file, config))
        .collect()
}

fn folders_above(file: &str) -> Vec<String> {
    let parts: Vec<&str> = file.split('/').collect();
    let parents = &parts[..parts.len() - 1];
    (0..parents.len())
        .map(|depth| parents[..=depth].join("/"))
        .rev()
        .collect()
}

fn extension_of(file: &str) -> &str {
    let name = file.rsplit('/').next().unwrap_or(file);
    name.rfind('.').map_or("", |dot| &name[dot..])
}

pub fn created_folders(test_map: &TestMap, changed_files: &[String]) -> Vec<String> {
    let added: Vec<&String> = changed_files
        .iter()
        .filter(|file| !test_map.inventory.contains_key(*file))
        .collect();
    if added.is_empty() {
        return vec![];
    }
    let known: HashSet<String> = test_map
        .inventory
        .keys()
        .flat_map(|file| folders_above(file))
        .collect();
    added
        .iter()
        .flat_map(|file| folders_above(file))
        .filter(|folder| !known.contains(folder))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

fn changed_paths(test_map: &TestMap, changed_files: &[String]) -> HashSet<String> {
    changed_files
        .iter()
        .cloned()
        .chain(created_folders(test_map, changed_files))
        .collect()
}

pub fn added_boot_file(
    test_map: &TestMap,
    changed_files: &[String],
    config: &Config,
) -> Option<AddedBootFile> {
    let known: Vec<&String> = test_map.inventory.keys().collect();
    let boot_files: HashSet<&String> = test_map.root.iter().collect();
    for file in changed_files {
        let already_known = test_map.inventory.contains_key(file) || boot_files.contains(file);
        if already_known || matches_any(file, &config.test_globs) {
            continue;
        }
        let extension = extension_of(file);
        let Some(folder) = folders_above(file).into_iter().find(|candidate| {
            let prefix = format!("{candidate}/");
            known.iter().any(|other| other.starts_with(&prefix))
        }) else {
            continue;
        };
        let prefix = format!("{folder}/");
        let siblings: Vec<&&String> = known
            .iter()
            .filter(|other| other.starts_with(&prefix) && extension_of(other) == extension)
            .collect();
        if !siblings.is_empty()
            && siblings
                .iter()
                .all(|sibling| boot_files.contains(**sibling))
        {
            return Some(AddedBootFile {
                file: file.clone(),
                folder,
                extension: extension.to_string(),
            });
        }
    }
    None
}

fn files_reaching(file: &str, test_map: &TestMap) -> HashSet<String> {
    let mut sources: HashMap<&String, Vec<&String>> = HashMap::new();
    for (source, targets) in &test_map.indirect_dependencies {
        for target in targets {
            sources.entry(target).or_default().push(source);
        }
    }
    let mut reaching = HashSet::new();
    let mut queue = vec![file.to_string()];
    while let Some(next) = queue.pop() {
        if reaching.contains(&next) {
            continue;
        }
        if let Some(found) = sources.get(&next) {
            queue.extend(found.iter().map(|source| source.to_string()));
        }
        reaching.insert(next);
    }
    reaching
}

fn has_dependent_spec(file: &str, test_map: &TestMap) -> bool {
    let reaching = files_reaching(file, test_map);
    test_map
        .specs
        .values()
        .any(|files| files.iter().any(|used| reaching.contains(used)))
}

pub fn boot_files_selected_by_dependents(
    test_map: &TestMap,
    changed_files: &[String],
    config: &Config,
) -> Vec<String> {
    if config.dependents_only_globs.is_empty() {
        return vec![];
    }
    let changed: HashSet<&String> = changed_files.iter().collect();
    test_map
        .root
        .iter()
        .filter(|file| {
            changed.contains(file)
                && matches_any(file, &config.dependents_only_globs)
                && has_dependent_spec(file, test_map)
        })
        .cloned()
        .collect()
}

fn boot_file_reason(changed: Option<&String>, added: Option<AddedBootFile>) -> Option<String> {
    if let Some(file) = changed {
        return Some(format!("boot file changed: {file}"));
    }
    added.map(|boot| {
        format!(
            "boot file added: {} (every {} file in {}/ is a boot file)",
            boot.file, boot.extension, boot.folder
        )
    })
}

fn stale_map(limit: Option<u64>, age: Option<u64>) -> Option<String> {
    let limit = limit?;
    match age {
        None => Some(format!("map age unknown, and max_map_age_hours is {limit}")),
        Some(age) if age > limit => Some(format!(
            "map is {age}h old, over the max_map_age_hours limit of {limit}h"
        )),
        Some(_) => None,
    }
}

pub fn full_run_checks(input: &SelectInput) -> Vec<FullRunCheck> {
    let Some(test_map) = input.test_map else {
        return vec![FullRunCheck {
            check: "no map",
            fired: Some("no map recorded".to_string()),
        }];
    };
    let config = input.config;
    let changed_files = changed_files_of(test_map, input.inventory, config);
    let changed = changed_paths(test_map, &changed_files);
    let full_run_hit = changed_files
        .iter()
        .find(|file| file.as_str() == CONFIG_FILE || matches_any(file, &config.full_run_globs));
    let handled: HashSet<String> = input
        .registries
        .iter()
        .map(|hit| hit.file.clone())
        .chain(input.routes.into_iter().flat_map(|hit| hit.files.clone()))
        .chain(boot_files_selected_by_dependents(
            test_map,
            &changed_files,
            config,
        ))
        .collect();
    let root_hit = test_map
        .root
        .iter()
        .find(|file| changed.contains(*file) && !handled.contains(*file));
    vec![
        FullRunCheck {
            check: "no map",
            fired: None,
        },
        FullRunCheck {
            check: "Ruby",
            fired: ruby_mismatch(test_map.ruby_version.as_deref(), input.ruby_version),
        },
        FullRunCheck {
            check: "map age",
            fired: stale_map(config.max_map_age_hours, input.map_age_hours),
        },
        FullRunCheck {
            check: "full-run file",
            fired: full_run_hit.map(|file| format!("full-run file changed: {file}")),
        },
        FullRunCheck {
            check: "boot file",
            fired: boot_file_reason(root_hit, added_boot_file(test_map, &changed_files, config)),
        },
    ]
}

pub fn select_specs(input: &SelectInput) -> Selection {
    let mut specs: Vec<String> = input.all_specs.to_vec();
    specs.sort();
    let firing = full_run_checks(input)
        .into_iter()
        .find_map(|check| check.fired);
    let Some(test_map) = input.test_map else {
        let why = firing.unwrap_or_else(|| "no map recorded".to_string());
        return full_run(&specs, &why, vec![]);
    };

    let config = input.config;
    let changed_files = changed_files_of(test_map, input.inventory, config);
    let changed = changed_paths(test_map, &changed_files);
    if let Some(why) = firing {
        return full_run(&specs, &why, changed_files);
    }

    let mut selected: BTreeMap<String, Vec<SelectionReason>> = BTreeMap::new();
    let mut skipped = vec![];
    let failed: HashSet<&String> = test_map.failed.iter().collect();

    for spec in specs {
        let mut reasons = vec![];
        let known = test_map.specs.contains_key(&spec);
        if !known {
            reasons.push(SelectionReason::NewSpec);
        }
        if changed.contains(&spec) {
            reasons.push(SelectionReason::SpecChanged);
        }
        if matches_any(&spec, &config.mandatory_test_globs) {
            reasons.push(SelectionReason::Mandatory);
        }
        if failed.contains(&spec) {
            reasons.push(SelectionReason::PreviouslyFailed);
        }
        if known {
            let dependencies = dependencies_of(&spec, test_map);
            let hit: Vec<String> = dependencies
                .iter()
                .filter(|file| changed.contains(*file))
                .cloned()
                .collect();
            if !hit.is_empty() {
                reasons.push(SelectionReason::DependencyChanged { files: hit });
            }
            for registry in input.registries {
                let mentioned = registry
                    .mentioning
                    .iter()
                    .any(|file| *file == spec || dependencies.contains(file));
                if mentioned {
                    reasons.push(SelectionReason::ConstantMentioned {
                        registry: registry.file.clone(),
                        constants: registry.constants.clone(),
                    });
                }
            }
            if let Some(routes) = input.routes
                && reaches_routes(&spec, &dependencies, routes)
            {
                reasons.push(SelectionReason::RouteChanged {
                    files: routes.files.clone(),
                });
            }
        }
        if reasons.is_empty() {
            skipped.push(spec);
        } else {
            selected.insert(spec, reasons);
        }
    }

    Selection {
        full: false,
        full_reason: None,
        selected,
        skipped,
        changed_files,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{FileLists, MAP_VERSION};

    const RUBY: &str = "4.0.10";
    const MANDATORY: &str = "spec/policies/every_policy_has_a_spec_spec.rb";

    fn strs(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    fn inventory_of(entries: &[(&str, &str)]) -> Inventory {
        entries
            .iter()
            .map(|(file, hash)| (file.to_string(), hash.to_string()))
            .collect()
    }

    fn lists(entries: &[(&str, &[&str])]) -> FileLists {
        entries
            .iter()
            .map(|(file, targets)| (file.to_string(), strs(targets)))
            .collect()
    }

    fn config() -> Config {
        Config {
            mandatory_test_globs: strs(&[MANDATORY]),
            ..Config::default()
        }
    }

    fn base_map() -> TestMap {
        TestMap {
            version: MAP_VERSION,
            created_at: "2026-01-01T00:00:00Z".to_string(),
            ruby_version: Some(RUBY.to_string()),
            inventory: inventory_of(&[
                ("app/models/shelf.rb", "g1"),
                ("app/models/partner.rb", "i1"),
                ("app/services/pricing/plan_lookup.rb", "p1"),
                ("config/pricing.yml", "y1"),
                ("config/boot.rb", "b1"),
                ("Gemfile.lock", "l1"),
                ("README.md", "r1"),
                ("spec/models/shelf_spec.rb", "s1"),
                ("spec/models/partner_spec.rb", "s2"),
                ("spec/services/pricing_spec.rb", "s3"),
                (MANDATORY, "s4"),
            ]),
            root: strs(&["config/boot.rb"]),
            specs: lists(&[
                (
                    "spec/models/shelf_spec.rb",
                    &["app/models/shelf.rb", "spec/models/shelf_spec.rb"],
                ),
                (
                    "spec/models/partner_spec.rb",
                    &["app/models/partner.rb"],
                ),
                (
                    "spec/services/pricing_spec.rb",
                    &["app/services/pricing/plan_lookup.rb"],
                ),
                (MANDATORY, &[]),
            ]),
            indirect_dependencies: lists(&[(
                "app/services/pricing/plan_lookup.rb",
                &["config/pricing.yml"],
            )]),
            failed: vec![],
            registries: Default::default(),
            history: vec![],
        }
    }

    fn all_specs_of(test_map: &TestMap) -> Vec<String> {
        test_map.specs.keys().cloned().collect()
    }

    fn changed_inventory(test_map: &TestMap, changes: &[(&str, Option<&str>)]) -> Inventory {
        let mut inventory = test_map.inventory.clone();
        for (file, hash) in changes {
            match hash {
                Some(hash) => inventory.insert(file.to_string(), hash.to_string()),
                None => inventory.remove(*file),
            };
        }
        inventory
    }

    fn run(
        test_map: &TestMap,
        inventory: &Inventory,
        config: &Config,
        registries: &[RegistryHit],
        routes: Option<&RouteHit>,
    ) -> Selection {
        let all_specs = all_specs_of(test_map);
        select_specs(&SelectInput {
            test_map: Some(test_map),
            inventory,
            all_specs: &all_specs,
            config,
            ruby_version: Some(RUBY),
            registries,
            routes,
            map_age_hours: None,
        })
    }

    fn select(changes: &[(&str, Option<&str>)]) -> Selection {
        let test_map = base_map();
        let inventory = changed_inventory(&test_map, changes);
        run(&test_map, &inventory, &config(), &[], None)
    }

    fn select_over(
        changes: &[(&str, Option<&str>)],
        modify: impl FnOnce(&mut TestMap),
    ) -> Selection {
        let mut test_map = base_map();
        let inventory = changed_inventory(&test_map, changes);
        modify(&mut test_map);
        run(&test_map, &inventory, &config(), &[], None)
    }

    fn selected_specs(selection: &Selection) -> Vec<&str> {
        selection.selected.keys().map(String::as_str).collect()
    }

    fn reasons<'a>(selection: &'a Selection, spec: &str) -> Option<&'a Vec<SelectionReason>> {
        selection.selected.get(spec)
    }

    fn dependency_changed(files: &[&str]) -> Vec<SelectionReason> {
        vec![SelectionReason::DependencyChanged { files: strs(files) }]
    }

    #[test]
    fn selects_only_specs_that_depend_on_the_changed_file_plus_mandatory() {
        let selection = select(&[("app/models/shelf.rb", Some("g2"))]);

        assert_eq!(
            selected_specs(&selection),
            vec!["spec/models/shelf_spec.rb", MANDATORY]
        );
    }

    #[test]
    fn explains_a_selected_spec_with_the_changed_dependency() {
        let selection = select(&[("app/models/shelf.rb", Some("g2"))]);

        assert_eq!(
            reasons(&selection, "spec/models/shelf_spec.rb"),
            Some(&dependency_changed(&["app/models/shelf.rb"]))
        );
    }

    #[test]
    fn follows_indirect_dependencies_to_data_files_opened_by_a_dependency() {
        let selection = select(&[("config/pricing.yml", Some("y2"))]);

        assert_eq!(
            reasons(&selection, "spec/services/pricing_spec.rb"),
            Some(&dependency_changed(&["config/pricing.yml"]))
        );
    }

    #[test]
    fn skips_a_spec_that_does_not_reach_the_changed_data_file() {
        let selection = select(&[("config/pricing.yml", Some("y2"))]);

        assert_eq!(reasons(&selection, "spec/models/shelf_spec.rb"), None);
    }

    #[test]
    fn selects_a_spec_when_the_spec_itself_changes() {
        let selection = select(&[("spec/models/partner_spec.rb", Some("s2b"))]);

        assert_eq!(
            reasons(&selection, "spec/models/partner_spec.rb"),
            Some(&vec![SelectionReason::SpecChanged])
        );
    }

    #[test]
    fn selects_everything_when_a_full_run_file_changes() {
        let selection = select(&[("Gemfile.lock", Some("l2"))]);

        assert!(selection.full);
        assert_eq!(selected_specs(&selection), all_specs_of(&base_map()));
        assert!(selection.full_reason.unwrap().contains("Gemfile.lock"));
    }

    #[test]
    fn selects_everything_when_specmap_yml_changes_or_appears() {
        let selection = select(&[(CONFIG_FILE, Some("c2"))]);

        assert!(selection.full);
        assert_eq!(
            selection.full_reason.as_deref(),
            Some("full-run file changed: .specmap/specmap.yml")
        );
    }

    #[test]
    fn leaves_a_changed_specmap_yml_alone_when_ignore_globs_lists_it() {
        let test_map = base_map();
        let inventory = changed_inventory(&test_map, &[(CONFIG_FILE, Some("c2"))]);
        let mut config = config();
        config.ignore_globs.push(CONFIG_FILE.to_string());

        let selection = run(&test_map, &inventory, &config, &[], None);

        assert!(!selection.full);
        assert!(selection.changed_files.is_empty());
    }

    #[test]
    fn still_selects_everything_for_a_changed_specmap_yml_only_a_wider_glob_matches() {
        let test_map = base_map();
        let inventory = changed_inventory(&test_map, &[(CONFIG_FILE, Some("c2"))]);
        let mut config = config();
        config.ignore_globs.push(".specmap/**".to_string());

        let selection = run(&test_map, &inventory, &config, &[], None);

        assert!(selection.full);
        assert_eq!(
            selection.full_reason.as_deref(),
            Some("full-run file changed: .specmap/specmap.yml")
        );
    }

    #[test]
    fn selects_everything_when_a_boot_file_changes() {
        let selection = select(&[("config/boot.rb", Some("b2"))]);

        assert!(selection.full);
        assert!(selection.full_reason.unwrap().contains("boot file"));
    }

    fn boot_folders(test_map: &mut TestMap) {
        test_map.inventory.extend(inventory_of(&[
            ("config/initializers/sidekiq.rb", "k1"),
            ("spec/rails_helper.rb", "h1"),
            ("spec/support/helpers/session.rb", "h2"),
        ]));
        test_map.root = strs(&[
            "config/boot.rb",
            "config/initializers/sidekiq.rb",
            "spec/rails_helper.rb",
            "spec/support/helpers/session.rb",
            "Gemfile.lock",
        ]);
    }

    fn added(file: &str) -> Selection {
        let mut test_map = base_map();
        boot_folders(&mut test_map);
        let mut inventory = test_map.inventory.clone();
        inventory.insert(file.to_string(), "new".to_string());
        let mut all_specs = all_specs_of(&test_map);
        if file.ends_with("_spec.rb") {
            all_specs.push(file.to_string());
        }
        select_specs(&SelectInput {
            test_map: Some(&test_map),
            inventory: &inventory,
            all_specs: &all_specs,
            config: &config(),
            ruby_version: Some(RUBY),
            registries: &[],
            routes: None,
            map_age_hours: None,
        })
    }

    #[test]
    fn selects_everything_for_a_new_file_next_to_boot_files() {
        let selection = added("config/initializers/zz_new.rb");

        assert!(selection.full);
        assert_eq!(
            selection.full_reason.as_deref(),
            Some(
                "boot file added: config/initializers/zz_new.rb (every .rb file in config/initializers/ is a boot file)"
            )
        );
    }

    #[test]
    fn selects_everything_for_a_new_file_above_boot_files_in_a_subfolder() {
        let selection = added("spec/support/zz_new.rb");

        assert!(selection.full);
        assert!(
            selection
                .full_reason
                .unwrap()
                .contains("every .rb file in spec/support/ is a boot file")
        );
    }

    #[test]
    fn selects_everything_for_a_new_file_in_a_new_subfolder_of_a_boot_folder() {
        let selection = added("spec/support/shared/zz_new.rb");

        assert!(selection.full);
        assert!(
            selection
                .full_reason
                .unwrap()
                .contains("boot file added: spec/support/shared/zz_new.rb")
        );
    }

    #[test]
    fn leaves_a_new_file_in_a_folder_without_boot_files_alone() {
        assert!(!added("app/models/zz_new.rb").full);
        assert!(!added("app/workers/zz_new.rb").full);
    }

    #[test]
    fn leaves_a_new_file_alone_when_files_of_its_kind_are_not_all_boot_files() {
        assert!(!added("config/zz_new.yml").full);
        assert!(!added("config/initializers/zz_new.yml").full);
    }

    #[test]
    fn leaves_a_new_file_at_the_top_of_the_project_alone() {
        assert!(!added("Rakefile").full);
    }

    #[test]
    fn treats_a_new_spec_as_a_new_spec_even_next_to_boot_files() {
        let selection = added("spec/zz_new_spec.rb");

        assert!(!selection.full);
        assert!(
            reasons(&selection, "spec/zz_new_spec.rb")
                .unwrap()
                .contains(&SelectionReason::NewSpec)
        );
    }

    #[test]
    fn leaves_a_new_ignored_file_alone() {
        assert!(!added("config/initializers/NOTES.md").full);
    }

    fn shelf_spec_with(files: &[&str]) -> impl FnOnce(&mut TestMap) {
        let files = strs(files);
        move |test_map| {
            test_map
                .specs
                .insert("spec/models/shelf_spec.rb".to_string(), files);
        }
    }

    #[test]
    fn selects_a_spec_when_a_file_it_only_checked_for_appears() {
        let selection = select_over(
            &[("config/local/overrides.yml", Some("o1"))],
            shelf_spec_with(&["app/models/shelf.rb", "config/local/overrides.yml"]),
        );

        assert!(!selection.full);
        assert_eq!(
            reasons(&selection, "spec/models/shelf_spec.rb"),
            Some(&dependency_changed(&["config/local/overrides.yml"]))
        );
    }

    #[test]
    fn skips_the_specs_that_did_not_check_for_the_new_file() {
        let selection = select_over(
            &[("config/local/overrides.yml", Some("o1"))],
            shelf_spec_with(&["app/models/shelf.rb", "config/local/overrides.yml"]),
        );

        assert!(
            selection
                .skipped
                .contains(&"spec/models/partner_spec.rb".to_string())
        );
    }

    #[test]
    fn selects_a_spec_when_a_folder_it_only_checked_for_appears() {
        let selection = select_over(
            &[("config/local/overrides.yml", Some("o1"))],
            shelf_spec_with(&["app/models/shelf.rb", "config/local"]),
        );

        assert!(!selection.full);
        assert_eq!(selection.changed_files, vec!["config/local/overrides.yml"]);
        assert_eq!(
            reasons(&selection, "spec/models/shelf_spec.rb"),
            Some(&dependency_changed(&["config/local"]))
        );
    }

    #[test]
    fn does_not_count_a_folder_as_new_when_the_map_knew_a_file_in_it() {
        let selection = select_over(
            &[("config/extra.yml", Some("e1"))],
            shelf_spec_with(&["app/models/shelf.rb", "config"]),
        );

        assert_eq!(reasons(&selection, "spec/models/shelf_spec.rb"), None);
    }

    #[test]
    fn selects_everything_when_a_folder_the_boot_checked_for_appears() {
        let selection = select_over(&[("config/local/overrides.yml", Some("o1"))], |test_map| {
            test_map.root = strs(&["config/boot.rb", "config/local"]);
        });

        assert!(selection.full);
        assert_eq!(
            selection.full_reason.as_deref(),
            Some("boot file changed: config/local")
        );
    }

    #[test]
    fn ignores_docs() {
        let selection = select(&[("README.md", Some("r2"))]);

        assert_eq!(selected_specs(&selection), vec![MANDATORY]);
        assert!(selection.changed_files.is_empty());
    }

    #[test]
    fn selects_a_new_spec_that_is_not_in_the_map() {
        let test_map = base_map();
        let inventory = changed_inventory(&test_map, &[("spec/new_spec.rb", Some("n"))]);
        let mut all_specs = all_specs_of(&test_map);
        all_specs.push("spec/new_spec.rb".to_string());

        let selection = select_specs(&SelectInput {
            test_map: Some(&test_map),
            inventory: &inventory,
            all_specs: &all_specs,
            config: &config(),
            ruby_version: Some(RUBY),
            registries: &[],
            routes: None,
            map_age_hours: None,
        });

        assert!(
            reasons(&selection, "spec/new_spec.rb")
                .unwrap()
                .contains(&SelectionReason::NewSpec)
        );
    }

    #[test]
    fn keeps_previously_failing_specs_selected() {
        let selection = select_over(&[], |test_map| {
            test_map.failed = strs(&["spec/models/partner_spec.rb"]);
        });

        assert_eq!(
            reasons(&selection, "spec/models/partner_spec.rb"),
            Some(&vec![SelectionReason::PreviouslyFailed])
        );
    }

    fn select_without_map() -> Selection {
        let all_specs = all_specs_of(&base_map());
        select_specs(&SelectInput {
            test_map: None,
            inventory: &Inventory::new(),
            all_specs: &all_specs,
            config: &config(),
            ruby_version: Some(RUBY),
            registries: &[],
            routes: None,
            map_age_hours: None,
        })
    }

    #[test]
    fn runs_everything_without_a_map() {
        let selection = select_without_map();

        assert!(selection.full);
        assert_eq!(selection.full_reason.as_deref(), Some("no map recorded"));
    }

    fn select_with_ruby(ruby_version: Option<&str>) -> Selection {
        let test_map = base_map();
        let all_specs = all_specs_of(&test_map);
        select_specs(&SelectInput {
            test_map: Some(&test_map),
            inventory: &test_map.inventory,
            all_specs: &all_specs,
            config: &config(),
            ruby_version,
            registries: &[],
            routes: None,
            map_age_hours: None,
        })
    }

    #[test]
    fn runs_everything_when_the_ruby_in_use_is_not_the_one_the_map_was_traced_with() {
        let selection = select_with_ruby(Some("4.0.11"));

        assert!(selection.full);
        assert_eq!(
            selection.full_reason.as_deref(),
            Some("Ruby changed: 4.0.10 -> 4.0.11")
        );
    }

    #[test]
    fn runs_everything_when_the_ruby_in_use_is_unknown() {
        let selection = select_with_ruby(None);

        assert!(selection.full);
        assert_eq!(
            selection.full_reason.as_deref(),
            Some("Ruby in use is unknown (map traced with 4.0.10)")
        );
    }

    #[test]
    fn runs_everything_when_the_map_does_not_say_which_ruby_traced_it() {
        let selection = select_over(&[], |test_map| test_map.ruby_version = None);

        assert!(selection.full);
        assert_eq!(
            selection.full_reason.as_deref(),
            Some("map does not record its Ruby (Ruby in use is 4.0.10)")
        );
    }

    const FLAGS: &str = "config/flags.rb";

    fn with_registry(extra: &[(&str, Option<&str>)], registries: &[RegistryHit]) -> Selection {
        let mut test_map = base_map();
        test_map.root.push(FLAGS.to_string());
        let mut changes = vec![(FLAGS, Some("f2"))];
        changes.extend_from_slice(extra);
        let inventory = changed_inventory(&test_map, &changes);
        run(&test_map, &inventory, &config(), registries, None)
    }

    fn registry_hit(constants: &[&str], mentioning: &[&str]) -> RegistryHit {
        RegistryHit {
            file: FLAGS.to_string(),
            constants: strs(constants),
            mentioning: strs(mentioning),
        }
    }

    #[test]
    fn runs_everything_when_a_boot_file_registry_changed_in_a_way_that_cannot_be_diffed() {
        let selection = with_registry(&[], &[]);

        assert!(selection.full);
        assert_eq!(
            selection.full_reason.as_deref(),
            Some("boot file changed: config/flags.rb")
        );
    }

    #[test]
    fn selects_the_specs_whose_dependencies_mention_a_changed_constant_instead_of_everything() {
        let selection = with_registry(
            &[],
            &[registry_hit(&["BULK_INVITES"], &["app/models/shelf.rb"])],
        );

        assert!(!selection.full);
        assert_eq!(
            reasons(&selection, "spec/models/shelf_spec.rb"),
            Some(&vec![SelectionReason::ConstantMentioned {
                registry: FLAGS.to_string(),
                constants: strs(&["BULK_INVITES"]),
            }])
        );
    }

    #[test]
    fn skips_the_specs_that_do_not_mention_the_changed_constant() {
        let selection = with_registry(
            &[],
            &[registry_hit(&["BULK_INVITES"], &["app/models/shelf.rb"])],
        );

        assert_eq!(reasons(&selection, "spec/models/partner_spec.rb"), None);
    }

    #[test]
    fn selects_a_spec_that_mentions_the_constant_itself() {
        let selection = with_registry(
            &[],
            &[registry_hit(
                &["BULK_INVITES"],
                &["spec/services/pricing_spec.rb"],
            )],
        );

        assert!(
            selection
                .selected
                .contains_key("spec/services/pricing_spec.rb")
        );
    }

    #[test]
    fn still_runs_everything_when_another_boot_file_changed_beside_the_registry() {
        let selection = with_registry(
            &[("config/boot.rb", Some("b2"))],
            &[registry_hit(&["X"], &[])],
        );

        assert!(selection.full);
        assert_eq!(
            selection.full_reason.as_deref(),
            Some("boot file changed: config/boot.rb")
        );
    }

    const FACTORY: &str = "spec/factories/shelves.rb";
    const PARENT: &str = "spec/factories/libraries.rb";
    const UNUSED: &str = "spec/factories/unused.rb";

    fn with_factories() -> TestMap {
        let mut test_map = base_map();
        test_map.root.extend(strs(&[FACTORY, PARENT, UNUSED]));
        test_map.inventory.extend(inventory_of(&[
            (FACTORY, "f1"),
            (PARENT, "w1"),
            (UNUSED, "u1"),
        ]));
        test_map.specs.insert(
            "spec/models/shelf_spec.rb".to_string(),
            strs(&["app/models/shelf.rb", FACTORY]),
        );
        test_map
            .indirect_dependencies
            .insert(FACTORY.to_string(), strs(&[PARENT]));
        test_map
    }

    fn opted_in() -> Config {
        Config {
            dependents_only_globs: strs(&["spec/factories/**"]),
            ..config()
        }
    }

    fn pick_factory(changes: &[(&str, Option<&str>)], config: &Config) -> Selection {
        let test_map = with_factories();
        let inventory = changed_inventory(&test_map, changes);
        run(&test_map, &inventory, config, &[], None)
    }

    #[test]
    fn runs_everything_when_the_boot_file_is_not_opted_in() {
        let selection = pick_factory(&[(FACTORY, Some("f2"))], &config());

        assert!(selection.full);
        assert_eq!(
            selection.full_reason,
            Some(format!("boot file changed: {FACTORY}"))
        );
    }

    #[test]
    fn selects_only_the_specs_that_depend_on_the_changed_boot_file() {
        let selection = pick_factory(&[(FACTORY, Some("f2"))], &opted_in());

        assert!(!selection.full);
        assert_eq!(
            reasons(&selection, "spec/models/shelf_spec.rb"),
            Some(&dependency_changed(&[FACTORY]))
        );
    }

    #[test]
    fn skips_the_specs_that_do_not_depend_on_the_changed_boot_file() {
        let selection = pick_factory(&[(FACTORY, Some("f2"))], &opted_in());

        assert_eq!(reasons(&selection, "spec/models/partner_spec.rb"), None);
        assert_eq!(reasons(&selection, "spec/services/pricing_spec.rb"), None);
    }

    #[test]
    fn counts_a_spec_that_reaches_the_boot_file_through_an_indirect_dependency() {
        let selection = pick_factory(&[(PARENT, Some("w2"))], &opted_in());

        assert!(!selection.full);
        assert_eq!(
            reasons(&selection, "spec/models/shelf_spec.rb"),
            Some(&dependency_changed(&[PARENT]))
        );
    }

    #[test]
    fn runs_everything_when_no_spec_depends_on_the_changed_boot_file() {
        let selection = pick_factory(&[(UNUSED, Some("u2"))], &opted_in());

        assert!(selection.full);
        assert_eq!(
            selection.full_reason,
            Some(format!("boot file changed: {UNUSED}"))
        );
    }

    #[test]
    fn selects_the_dependents_of_a_deleted_boot_file() {
        let selection = pick_factory(&[(FACTORY, None)], &opted_in());

        assert!(!selection.full);
        assert!(selection.selected.contains_key("spec/models/shelf_spec.rb"));
    }

    #[test]
    fn still_runs_everything_when_another_boot_file_changed_beside_the_opted_in_one() {
        let selection = pick_factory(
            &[(FACTORY, Some("f2")), ("config/boot.rb", Some("b2"))],
            &opted_in(),
        );

        assert!(selection.full);
        assert_eq!(
            selection.full_reason.as_deref(),
            Some("boot file changed: config/boot.rb")
        );
    }

    #[test]
    fn lets_full_run_globs_win_over_dependents_only_globs() {
        let config = Config {
            full_run_globs: strs(&["spec/factories/**"]),
            ..opted_in()
        };

        let selection = pick_factory(&[(FACTORY, Some("f2"))], &config);

        assert!(selection.full);
        assert_eq!(
            selection.full_reason,
            Some(format!("full-run file changed: {FACTORY}"))
        );
    }

    #[test]
    fn runs_everything_for_a_new_file_in_a_folder_loaded_whole_at_boot() {
        let selection = pick_factory(&[("spec/factories/new.rb", Some("n1"))], &opted_in());

        assert!(selection.full);
        assert!(
            selection
                .full_reason
                .unwrap()
                .contains("boot file added: spec/factories/new.rb")
        );
    }

    const ROUTES: &str = "config/routes.rb";
    const REQUEST: &str = "spec/requests/shelves_spec.rb";

    fn with_routes() -> TestMap {
        let mut test_map = base_map();
        test_map.root.push(ROUTES.to_string());
        test_map
            .inventory
            .insert(ROUTES.to_string(), "r1".to_string());
        test_map.specs.extend(lists(&[
            (REQUEST, &[]),
            (
                "spec/controllers/shelves_spec.rb",
                &["app/controllers/shelves_controller.rb"],
            ),
            (
                "spec/mailers/shelf_mailer_spec.rb",
                &["app/views/shelves/show.html.erb"],
            ),
        ]));
        test_map
    }

    fn pick_routes(hit: Option<&RouteHit>, extra: &[(&str, Option<&str>)]) -> Selection {
        let test_map = with_routes();
        let mut changes = vec![(ROUTES, Some("r2"))];
        changes.extend_from_slice(extra);
        let inventory = changed_inventory(&test_map, &changes);
        run(&test_map, &inventory, &config(), &[], hit)
    }

    fn route_hit(mentioning: &[&str]) -> RouteHit {
        RouteHit {
            files: strs(&[ROUTES]),
            mentioning: strs(mentioning),
        }
    }

    fn route_changed() -> Vec<SelectionReason> {
        vec![SelectionReason::RouteChanged {
            files: strs(&[ROUTES]),
        }]
    }

    #[test]
    fn runs_everything_when_route_files_are_not_opted_in() {
        let selection = pick_routes(None, &[]);

        assert!(selection.full);
        assert_eq!(
            selection.full_reason,
            Some(format!("boot file changed: {ROUTES}"))
        );
    }

    #[test]
    fn selects_request_like_specs_and_specs_that_reach_a_controller_or_a_view() {
        let selection = pick_routes(Some(&route_hit(&[])), &[]);

        assert!(!selection.full);
        assert_eq!(reasons(&selection, REQUEST), Some(&route_changed()));
        assert_eq!(
            reasons(&selection, "spec/controllers/shelves_spec.rb"),
            Some(&route_changed())
        );
        assert_eq!(
            reasons(&selection, "spec/mailers/shelf_mailer_spec.rb"),
            Some(&route_changed())
        );
    }

    #[test]
    fn selects_the_specs_that_reach_a_file_building_urls() {
        let selection = pick_routes(Some(&route_hit(&["app/models/partner.rb"])), &[]);

        assert_eq!(
            reasons(&selection, "spec/models/partner_spec.rb"),
            Some(&route_changed())
        );
    }

    #[test]
    fn skips_the_specs_that_cannot_reach_a_route() {
        let selection = pick_routes(Some(&route_hit(&["app/models/partner.rb"])), &[]);

        assert_eq!(reasons(&selection, "spec/models/shelf_spec.rb"), None);
        assert_eq!(reasons(&selection, "spec/services/pricing_spec.rb"), None);
    }

    #[test]
    fn selects_a_spec_that_builds_a_url_itself() {
        let selection = pick_routes(Some(&route_hit(&["spec/models/shelf_spec.rb"])), &[]);

        assert_eq!(
            reasons(&selection, "spec/models/shelf_spec.rb"),
            Some(&route_changed())
        );
    }

    #[test]
    fn still_runs_everything_when_another_boot_file_changed_beside_the_routes() {
        let selection = pick_routes(Some(&route_hit(&[])), &[("config/boot.rb", Some("b2"))]);

        assert!(selection.full);
        assert_eq!(
            selection.full_reason.as_deref(),
            Some("boot file changed: config/boot.rb")
        );
    }

    #[test]
    fn is_deterministic() {
        let changes = [("app/models/shelf.rb", Some("g2"))];

        assert_eq!(select(&changes), select(&changes));
    }

    fn checks(changes: &[(&str, Option<&str>)], ruby_version: &str) -> Vec<FullRunCheck> {
        let test_map = base_map();
        let inventory = changed_inventory(&test_map, changes);
        let all_specs = all_specs_of(&test_map);
        full_run_checks(&SelectInput {
            test_map: Some(&test_map),
            inventory: &inventory,
            all_specs: &all_specs,
            config: &config(),
            ruby_version: Some(ruby_version),
            registries: &[],
            routes: None,
            map_age_hours: None,
        })
    }

    fn check(check: &'static str, fired: Option<&str>) -> FullRunCheck {
        FullRunCheck {
            check,
            fired: fired.map(str::to_string),
        }
    }

    #[test]
    fn reports_only_the_missing_map_when_there_is_none() {
        let checks = full_run_checks(&SelectInput {
            test_map: None,
            inventory: &Inventory::new(),
            all_specs: &[],
            config: &config(),
            ruby_version: None,
            registries: &[],
            routes: None,
            map_age_hours: None,
        });

        assert_eq!(checks, vec![check("no map", Some("no map recorded"))]);
    }

    #[test]
    fn evaluates_every_check_without_firing_when_nothing_changed() {
        assert_eq!(
            checks(&[], RUBY),
            vec![
                check("no map", None),
                check("Ruby", None),
                check("map age", None),
                check("full-run file", None),
                check("boot file", None),
            ]
        );
    }

    #[test]
    fn evaluates_every_check_in_the_order_select_specs_applies_them() {
        assert_eq!(
            checks(
                &[("Gemfile.lock", Some("l2")), ("config/boot.rb", Some("b2"))],
                "4.0.11"
            ),
            vec![
                check("no map", None),
                check("Ruby", Some("Ruby changed: 4.0.10 -> 4.0.11")),
                check("map age", None),
                check("full-run file", Some("full-run file changed: Gemfile.lock")),
                check("boot file", Some("boot file changed: config/boot.rb")),
            ]
        );
    }

    #[test]
    fn agrees_with_select_specs_on_the_reason_for_a_full_run() {
        let test_map = base_map();
        let inventory = changed_inventory(
            &test_map,
            &[("Gemfile.lock", Some("l2")), ("config/boot.rb", Some("b2"))],
        );
        let all_specs = all_specs_of(&test_map);
        let input = SelectInput {
            test_map: Some(&test_map),
            inventory: &inventory,
            all_specs: &all_specs,
            config: &config(),
            ruby_version: Some(RUBY),
            registries: &[],
            routes: None,
            map_age_hours: None,
        };

        let first_fired = full_run_checks(&input)
            .into_iter()
            .find_map(|check| check.fired);

        assert_eq!(select_specs(&input).full_reason, first_fired);
    }

    #[test]
    fn collects_the_dependencies_of_a_spec_transitively() {
        let test_map = base_map();

        assert_eq!(
            dependencies_of("spec/services/pricing_spec.rb", &test_map)
                .into_iter()
                .collect::<Vec<_>>(),
            vec!["app/services/pricing/plan_lookup.rb", "config/pricing.yml"]
        );
    }

    #[test]
    fn collects_no_dependencies_for_an_unknown_spec() {
        assert!(dependencies_of("spec/unknown_spec.rb", &base_map()).is_empty());
    }

    fn selection_of(entries: Vec<(&str, Vec<SelectionReason>)>) -> Selection {
        Selection {
            full: false,
            full_reason: None,
            selected: entries
                .into_iter()
                .map(|(spec, reasons)| (spec.to_string(), reasons))
                .collect(),
            skipped: vec![],
            changed_files: vec![],
        }
    }

    fn dependency() -> SelectionReason {
        SelectionReason::DependencyChanged {
            files: vec!["a.rb".to_string()],
        }
    }

    #[test]
    fn run_order_puts_changed_specs_before_dependency_specs() {
        let selection = selection_of(vec![
            ("spec/a_spec.rb", vec![dependency()]),
            ("spec/z_spec.rb", vec![SelectionReason::SpecChanged]),
        ]);
        assert_eq!(
            run_order(&selection),
            vec!["spec/z_spec.rb", "spec/a_spec.rb"]
        );
    }

    #[test]
    fn run_order_puts_previously_failed_specs_first() {
        let selection = selection_of(vec![
            ("spec/a_spec.rb", vec![dependency()]),
            ("spec/z_spec.rb", vec![SelectionReason::PreviouslyFailed]),
        ]);
        assert_eq!(
            run_order(&selection),
            vec!["spec/z_spec.rb", "spec/a_spec.rb"]
        );
    }

    #[test]
    fn run_order_puts_mandatory_specs_after_dependency_specs() {
        let selection = selection_of(vec![
            ("spec/a_spec.rb", vec![SelectionReason::Mandatory]),
            ("spec/z_spec.rb", vec![dependency()]),
        ]);
        assert_eq!(
            run_order(&selection),
            vec!["spec/z_spec.rb", "spec/a_spec.rb"]
        );
    }

    #[test]
    fn run_order_ranks_a_spec_by_its_strongest_reason() {
        let selection = selection_of(vec![
            ("spec/a_spec.rb", vec![dependency()]),
            (
                "spec/z_spec.rb",
                vec![SelectionReason::Mandatory, SelectionReason::SpecChanged],
            ),
        ]);
        assert_eq!(
            run_order(&selection),
            vec!["spec/z_spec.rb", "spec/a_spec.rb"]
        );
    }

    #[test]
    fn run_order_sorts_by_path_within_the_same_priority() {
        let selection = selection_of(vec![
            ("spec/b_spec.rb", vec![dependency()]),
            ("spec/a_spec.rb", vec![dependency()]),
        ]);
        assert_eq!(
            run_order(&selection),
            vec!["spec/a_spec.rb", "spec/b_spec.rb"]
        );
    }

    #[test]
    fn run_order_keeps_every_selected_spec() {
        let selection = selection_of(vec![
            ("spec/a_spec.rb", vec![dependency()]),
            ("spec/b_spec.rb", vec![SelectionReason::Mandatory]),
            ("spec/c_spec.rb", vec![SelectionReason::NewSpec]),
        ]);
        assert_eq!(run_order(&selection).len(), selection.selected.len());
    }

    #[test]
    fn verdict_of_a_partial_selection_counts_the_specs() {
        let selection = selection_of(vec![("spec/a_spec.rb", vec![dependency()])]);
        assert_eq!(verdict(&selection, 40), "running 1 of 40 specs");
    }

    #[test]
    fn verdict_of_a_full_run_gives_the_reason() {
        let selection = full_run(
            &["spec/a_spec.rb".to_string(), "spec/b_spec.rb".to_string()],
            "no map recorded",
            vec![],
        );
        assert_eq!(
            verdict(&selection, 2),
            "running 2 of 2 specs (no map recorded)"
        );
    }

    #[test]
    fn verdict_of_an_empty_selection_says_no_affected_specs() {
        let selection = selection_of(vec![]);
        assert_eq!(verdict(&selection, 40), "no affected specs (0 of 40)");
    }

    fn selection_with_map_age(limit: Option<u64>, age: Option<u64>) -> Selection {
        let test_map = base_map();
        let inventory = changed_inventory(&test_map, &[]);
        let all_specs = all_specs_of(&test_map);
        let mut limited = config();
        limited.max_map_age_hours = limit;
        select_specs(&SelectInput {
            test_map: Some(&test_map),
            inventory: &inventory,
            all_specs: &all_specs,
            config: &limited,
            ruby_version: Some(RUBY),
            registries: &[],
            routes: None,
            map_age_hours: age,
        })
    }

    #[test]
    fn a_map_over_the_age_limit_runs_every_spec_and_says_why() {
        let selection = selection_with_map_age(Some(25), Some(30));
        assert_eq!(
            selection.full_reason.as_deref(),
            Some("map is 30h old, over the max_map_age_hours limit of 25h")
        );
    }

    #[test]
    fn a_map_at_the_age_limit_still_selects() {
        assert!(!selection_with_map_age(Some(25), Some(25)).full);
    }

    #[test]
    fn a_map_of_unknown_age_runs_every_spec_when_a_limit_is_set() {
        let selection = selection_with_map_age(Some(25), None);
        assert_eq!(
            selection.full_reason.as_deref(),
            Some("map age unknown, and max_map_age_hours is 25")
        );
    }

    #[test]
    fn no_age_limit_never_widens_a_selection() {
        assert!(!selection_with_map_age(None, Some(100_000)).full);
    }

    #[test]
    fn a_map_of_unknown_age_still_selects_when_no_limit_is_set() {
        assert!(!selection_with_map_age(None, None).full);
    }
}
