use crate::glob::matches_any;
use specmap_config::{CONFIG_FILE, Config};

pub fn is_ignored(file: &str, config: &Config) -> bool {
    if file == CONFIG_FILE {
        return config.ignore_globs.iter().any(|glob| glob == CONFIG_FILE);
    }
    matches_any(file, &config.ignore_globs)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config_ignoring(globs: &[&str]) -> Config {
        Config {
            ignore_globs: globs.iter().map(|glob| glob.to_string()).collect(),
            ..Config::default()
        }
    }

    #[test]
    fn ignores_a_file_matching_an_ignore_glob() {
        assert!(is_ignored("docs/a.txt", &config_ignoring(&["docs/**"])));
    }

    #[test]
    fn does_not_ignore_other_files() {
        assert!(!is_ignored("app/a.rb", &config_ignoring(&["docs/**"])));
    }

    #[test]
    fn never_ignores_the_config_file_through_a_wildcard() {
        assert!(!is_ignored(CONFIG_FILE, &config_ignoring(&[".specmap/**"])));
    }

    #[test]
    fn ignores_the_config_file_when_it_is_named_exactly() {
        assert!(is_ignored(CONFIG_FILE, &config_ignoring(&[CONFIG_FILE])));
    }
}
