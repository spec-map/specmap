use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone)]
pub struct CliResult {
    pub stdout: String,
    pub stderr: String,
    pub exit_code: i32,
}

impl CliResult {
    pub fn json<T: serde::de::DeserializeOwned>(&self) -> T {
        serde_json::from_str(&self.stdout).unwrap()
    }
}

pub fn specmap_bin() -> PathBuf {
    if let Some(path) = std::env::var_os("SPECMAP_BIN") {
        return PathBuf::from(path);
    }
    let exe = std::env::current_exe().unwrap();
    let profile_dir = exe.parent().unwrap().parent().unwrap();
    profile_dir.join(format!("specmap{}", std::env::consts::EXE_SUFFIX))
}

pub fn specmap(args: &[&str], cwd: &Path, env: &BTreeMap<String, String>) -> CliResult {
    let output = Command::new(specmap_bin())
        .args(args)
        .current_dir(cwd)
        .envs(env)
        .output()
        .unwrap();
    CliResult {
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        exit_code: output.status.code().unwrap_or(1),
    }
}
