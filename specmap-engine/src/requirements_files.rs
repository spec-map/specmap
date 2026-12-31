use crate::git::list_files;
use anyhow::{Context, Result};
use specmap_core::glob::matches_any;
use specmap_core::requirements::{RequirementSources, RequirementsReport, check_requirements};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

const REQUIREMENTS_FILE: &str = "REQUIREMENTS.md";
const DOCUMENT_GLOBS: [&str; 2] = ["README.md", "docs/developer/**/*.md"];
const TEST_GLOBS: [&str; 2] = ["specmap-*/src/**/*.rs", "specmap-*/tests/**/*.rs"];

fn globs(patterns: &[&str]) -> Vec<String> {
    patterns.iter().map(|pattern| pattern.to_string()).collect()
}

fn read_matching(
    root: &Path,
    files: &[String],
    patterns: &[String],
) -> Result<BTreeMap<String, String>> {
    files
        .iter()
        .filter(|file| matches_any(file, patterns))
        .map(|file| {
            let text = fs::read_to_string(root.join(file))
                .with_context(|| format!("could not read {file}"))?;
            Ok((file.clone(), text))
        })
        .collect()
}

pub fn check_repository(root: &Path) -> Result<RequirementsReport> {
    let requirements = fs::read_to_string(root.join(REQUIREMENTS_FILE))
        .with_context(|| format!("could not read {REQUIREMENTS_FILE}"))?;
    let files = list_files(root)?;
    Ok(check_requirements(&RequirementSources {
        requirements,
        documents: read_matching(root, &files, &globs(&DOCUMENT_GLOBS))?,
        tests: read_matching(root, &files, &globs(&TEST_GLOBS))?,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use specmap_core::requirements::{Coverage, Problem, ProblemKind};
    use std::process::Command;

    fn repository(files: &[(&str, &str)]) -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        Command::new("git")
            .args(["init", "-q"])
            .current_dir(dir.path())
            .status()
            .unwrap();
        for (file, content) in files {
            let path = dir.path().join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, content).unwrap();
        }
        dir
    }

    fn tagged(name: &str) -> String {
        format!("#[test]\nfn {name}() {{}}\n")
    }

    #[test]
    fn reads_the_requirements_the_docs_and_the_test_names_from_disk() {
        let dir = repository(&[
            ("REQUIREMENTS.md", "### FR1 — record\n### FR2 — select\n"),
            ("README.md", "See FR1."),
            (
                "docs/developer/references/features.md",
                "FR2 is planned, FR3 is not defined.",
            ),
            (
                "specmap-core/src/a.rs",
                &tagged(&format!("{}1_works", "fr")),
            ),
            (
                "specmap-cli/tests/b.rs",
                &tagged(&format!("{}9_stray", "fr")),
            ),
        ]);

        let report = check_repository(dir.path()).unwrap();

        assert_eq!(
            report.coverage,
            vec![
                Coverage {
                    id: "FR1".to_string(),
                    documents: vec!["README.md".to_string()],
                    tests: vec!["specmap-core/src/a.rs".to_string()],
                },
                Coverage {
                    id: "FR2".to_string(),
                    documents: vec!["docs/developer/references/features.md".to_string()],
                    tests: vec![],
                },
            ]
        );
        assert_eq!(
            report.problems,
            vec![
                Problem {
                    kind: ProblemKind::DanglingReference,
                    id: "FR3".to_string(),
                    file: Some("docs/developer/references/features.md".to_string()),
                },
                Problem {
                    kind: ProblemKind::OrphanTestTag,
                    id: "FR9".to_string(),
                    file: Some("specmap-cli/tests/b.rs".to_string()),
                },
            ]
        );
    }

    #[test]
    fn fails_when_the_requirements_file_is_missing() {
        let dir = repository(&[]);

        let error = check_repository(dir.path()).unwrap_err();

        assert!(error.to_string().contains("REQUIREMENTS.md"));
    }
}
