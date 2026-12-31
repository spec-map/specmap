use std::cmp::Ordering;

pub const MINIMUM_RUBY: &str = "4.0.10";

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error(
    "The traced run used Ruby {version}, and nothing was recorded. specmap supports Ruby {MINIMUM_RUBY} and later. Run it with a supported Ruby: an older one may not report every file a spec uses, which would skip specs that should run."
)]
pub struct UnsupportedRubyError {
    pub version: String,
}

impl UnsupportedRubyError {
    pub fn new(version: &str) -> Self {
        Self {
            version: version.to_string(),
        }
    }
}

fn parts(version: &str) -> Vec<Option<u64>> {
    version
        .split('.')
        .map(|part| part.parse::<u64>().ok())
        .collect()
}

pub fn compare_versions(a: &str, b: &str) -> Ordering {
    let left = parts(a);
    let right = parts(b);
    let length = left.len().max(right.len());
    for index in 0..length {
        let left_part = left.get(index).copied().flatten().unwrap_or(0);
        let right_part = right.get(index).copied().flatten().unwrap_or(0);
        match left_part.cmp(&right_part) {
            Ordering::Equal => {}
            other => return other,
        }
    }
    Ordering::Equal
}

pub fn is_supported_ruby(version: &str) -> bool {
    parts(version).iter().all(Option::is_some)
        && compare_versions(version, MINIMUM_RUBY) != Ordering::Less
}

pub fn assert_supported_ruby(version: Option<&str>) -> Result<(), UnsupportedRubyError> {
    match version {
        Some(version) if !is_supported_ruby(version) => Err(UnsupportedRubyError::new(version)),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_the_minimum_and_later_versions() {
        let accepted = ["4.0.10", "4.0.11", "4.1.0", "4.10.0", "5.0.0"].map(is_supported_ruby);
        assert_eq!(accepted, [true; 5]);
    }

    #[test]
    fn rejects_earlier_versions_comparing_numbers_and_not_strings() {
        let accepted = ["4.0.9", "4.0.2", "4.0.0", "3.4.7", "3.2.0"].map(is_supported_ruby);
        assert_eq!(accepted, [false; 5]);
    }

    #[test]
    fn rejects_a_version_it_cannot_read() {
        let accepted = ["", "unknown", "4.x.1"].map(is_supported_ruby);
        assert_eq!(accepted, [false; 3]);
    }

    #[test]
    fn orders_by_number() {
        assert_eq!(compare_versions("4.0.10", "4.0.9"), Ordering::Greater);
    }

    #[test]
    fn treats_missing_parts_as_zero() {
        assert_eq!(compare_versions("4.0", "4.0.0"), Ordering::Equal);
    }

    #[test]
    fn orders_an_earlier_major_first() {
        assert_eq!(compare_versions("3.9.9", "4.0.0"), Ordering::Less);
    }

    #[test]
    fn the_error_names_the_version_it_saw() {
        assert!(
            UnsupportedRubyError::new("4.0.2")
                .to_string()
                .contains("Ruby 4.0.2")
        );
    }

    #[test]
    fn the_error_names_the_minimum() {
        assert!(
            UnsupportedRubyError::new("4.0.2")
                .to_string()
                .contains("4.0.10 and later")
        );
    }

    #[test]
    fn passes_a_supported_ruby() {
        assert!(assert_supported_ruby(Some("4.0.10")).is_ok());
    }

    #[test]
    fn passes_an_unknown_ruby_it_cannot_judge() {
        assert!(assert_supported_ruby(None).is_ok());
    }

    #[test]
    fn fails_an_older_ruby_the_way_a_traced_run_does() {
        assert_eq!(
            assert_supported_ruby(Some("4.0.2")),
            Err(UnsupportedRubyError::new("4.0.2"))
        );
    }
}
