use anyhow::{Result, bail};
use std::path::{Component, Path, PathBuf};
use std::process::Command;

fn normalized(path: &Path) -> PathBuf {
    let mut result = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                result.pop();
            }
            other => result.push(other),
        }
    }
    result
}

fn resolve(flag: &str) -> PathBuf {
    let path = std::path::absolute(flag).unwrap_or_else(|_| PathBuf::from(flag));
    normalized(&path)
}

pub fn project_folder(flag: &str) -> Result<PathBuf> {
    let root = resolve(flag);
    match std::fs::metadata(&root) {
        Err(_) => bail!("--root {flag}: no such folder ({})", root.display()),
        Ok(metadata) if !metadata.is_dir() => {
            bail!("--root {flag}: not a folder ({})", root.display())
        }
        Ok(_) => Ok(root),
    }
}

pub fn git_project(flag: &str) -> Result<PathBuf> {
    let root = project_folder(flag)?;
    let inside = Command::new("git")
        .args(["rev-parse", "--is-inside-work-tree"])
        .current_dir(&root)
        .output();
    let is_inside = matches!(
        &inside,
        Ok(output) if output.status.success()
            && String::from_utf8_lossy(&output.stdout).trim() == "true"
    );
    if !is_inside {
        bail!(
            "--root {flag}: not inside a git repository ({}). specmap lists the project's files with git.",
            root.display()
        );
    }
    Ok(root)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn base() -> (tempfile::TempDir, PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let path = fs::canonicalize(dir.path()).unwrap();
        (dir, path)
    }

    fn init(path: &Path) {
        Command::new("git")
            .args(["init", "-q"])
            .current_dir(path)
            .output()
            .unwrap();
    }

    #[test]
    fn project_folder_returns_the_absolute_path_of_an_existing_folder() {
        let (_dir, base) = base();
        assert_eq!(project_folder(base.to_str().unwrap()).unwrap(), base);
    }

    #[test]
    fn project_folder_names_the_flag_and_the_path_when_the_folder_does_not_exist() {
        let (_dir, base) = base();
        let missing = base.join("missing");
        let error = project_folder(missing.to_str().unwrap()).unwrap_err();
        assert!(
            error
                .to_string()
                .starts_with(&format!("--root {}: no such folder", missing.display()))
        );
    }

    #[test]
    fn project_folder_refuses_a_file() {
        let (_dir, base) = base();
        fs::write(base.join("file"), "").unwrap();
        let error = project_folder(base.join("file").to_str().unwrap()).unwrap_err();
        assert!(error.to_string().contains(": not a folder ("));
    }

    #[test]
    fn git_project_accepts_the_top_of_a_repository_even_one_with_no_commits() {
        let (_dir, base) = base();
        init(&base);
        assert_eq!(git_project(base.to_str().unwrap()).unwrap(), base);
    }

    #[test]
    fn git_project_accepts_a_folder_inside_a_repository() {
        let (_dir, base) = base();
        init(&base);
        fs::create_dir(base.join("app")).unwrap();
        assert_eq!(
            git_project(base.join("app").to_str().unwrap()).unwrap(),
            base.join("app")
        );
    }

    #[test]
    fn git_project_refuses_a_folder_outside_any_repository() {
        let (_dir, base) = base();
        let error = git_project(base.to_str().unwrap()).unwrap_err();
        assert!(
            error
                .to_string()
                .contains(": not inside a git repository (")
        );
    }

    #[test]
    fn git_project_refuses_a_missing_folder_before_asking_git() {
        let (_dir, base) = base();
        let error = git_project(base.join("missing").to_str().unwrap()).unwrap_err();
        assert!(error.to_string().contains(": no such folder"));
    }
}
