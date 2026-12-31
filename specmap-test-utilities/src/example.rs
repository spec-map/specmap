use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf()
}

pub fn example_dir() -> PathBuf {
    repo_root().join("examples/rails_app")
}

pub fn copied_from_example(path_in_example: &str) -> bool {
    let path = path_in_example.replace('\\', "/");
    if path == ".specmap" || path == ".specmap/specmap.yml" {
        return true;
    }
    let first = path.split('/').next().unwrap_or("");
    let left_out = matches!(first, "log" | "tmp" | ".specmap") || path.starts_with("vendor/bundle");
    !left_out || path.is_empty()
}

pub fn copy_example(from: &Path, to: &Path) -> io::Result<()> {
    copy_dir(from, from, to)
}

fn copy_dir(base: &Path, dir: &Path, to: &Path) -> io::Result<()> {
    fs::create_dir_all(to.join(dir.strip_prefix(base).unwrap()))?;
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let relative = path.strip_prefix(base).unwrap();
        if !copied_from_example(&relative.to_string_lossy()) {
            continue;
        }
        let target = to.join(relative);
        if entry.file_type()?.is_dir() {
            copy_dir(base, &path, to)?;
        } else {
            fs::copy(&path, target)?;
        }
    }
    Ok(())
}
