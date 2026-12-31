use globset::{GlobBuilder, GlobSet, GlobSetBuilder};
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex};

type Compiled = Arc<Option<GlobSet>>;

static COMPILED: LazyLock<Mutex<HashMap<Vec<String>, Compiled>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

fn compile(globs: &[String]) -> Option<GlobSet> {
    if globs.is_empty() {
        return None;
    }
    let mut builder = GlobSetBuilder::new();
    for glob in globs {
        if let Ok(compiled) = GlobBuilder::new(glob).literal_separator(true).build() {
            builder.add(compiled);
        }
    }
    builder.build().ok()
}

fn matcher_for(globs: &[String]) -> Compiled {
    let mut cache = COMPILED.lock().unwrap_or_else(|error| error.into_inner());
    cache
        .entry(globs.to_vec())
        .or_insert_with(|| Arc::new(compile(globs)))
        .clone()
}

pub fn matches_any(file: &str, globs: &[String]) -> bool {
    match matcher_for(globs).as_ref() {
        Some(set) => set.is_match(file),
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn globs(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    #[test]
    fn matches_a_dotfile_under_a_recursive_glob() {
        assert!(matches_any("docker/postgres/.env", &globs(&["docker/**"])));
    }

    #[test]
    fn matches_a_dotfile_directly_under_a_recursive_glob() {
        assert!(matches_any("config/.env", &globs(&["config/**"])));
    }

    #[test]
    fn matches_a_dotfile_with_a_long_name_under_a_recursive_glob() {
        assert!(matches_any(
            "public/assets/.sprockets-manifest-1a2b.json",
            &globs(&["public/**"])
        ));
    }

    #[test]
    fn matches_a_file_inside_a_dot_directory_with_a_leading_recursive_glob() {
        assert!(matches_any(
            ".github/pull_request_template.md",
            &globs(&["**/*.md"])
        ));
    }

    #[test]
    fn matches_a_file_inside_a_dot_directory_in_the_middle_of_a_path() {
        assert!(matches_any(
            "spec/.shared/thing_spec.rb",
            &globs(&["spec/**/*_spec.rb"])
        ));
    }

    #[test]
    fn matches_a_dotfile_with_a_single_segment_wildcard() {
        assert!(matches_any("config/.env", &globs(&["config/*"])));
    }

    #[test]
    fn matches_a_literal_dotfile_glob() {
        assert!(matches_any(".rspec", &globs(&[".rspec"])));
    }

    #[test]
    fn matches_a_state_folder_glob() {
        assert!(matches_any(
            ".specmap/map/meta.json",
            &globs(&[".specmap/**"])
        ));
    }

    #[test]
    fn matches_a_plain_folder_glob() {
        assert!(matches_any(
            "db/migrate/001_init.rb",
            &globs(&["db/migrate/**"])
        ));
    }

    #[test]
    fn does_not_match_a_sibling_folder_with_a_longer_name() {
        assert!(!matches_any("configx/.env", &globs(&["config/**"])));
    }

    #[test]
    fn does_not_match_when_no_glob_fits() {
        assert!(!matches_any("config/.env", &globs(&["db/**", "Gemfile"])));
    }

    #[test]
    fn does_not_match_another_extension() {
        assert!(!matches_any("docs/a.txt", &globs(&["**/*.md"])));
    }

    #[test]
    fn matches_nothing_without_globs() {
        assert!(!matches_any("Gemfile", &[]));
    }

    #[test]
    fn a_single_wildcard_does_not_cross_a_slash() {
        assert!(!matches_any("config/a/b.rb", &globs(&["config/*.rb"])));
    }

    #[test]
    fn matches_braces() {
        assert!(matches_any(
            "spec/models/a_spec.rb",
            &globs(&["spec/{models,requests}/**"])
        ));
    }
}
