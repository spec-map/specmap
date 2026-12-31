use crate::example::example_dir;
use std::process::Command;
use std::sync::OnceLock;

const LOAD_PATHS: &str =
    "puts Gem.loaded_specs.fetch('specmap').full_require_paths.join(File::PATH_SEPARATOR)";

static PATHS: OnceLock<String> = OnceLock::new();

pub fn tracer_load_paths() -> &'static str {
    PATHS.get_or_init(|| {
        let output = Command::new("bundle")
            .args(["exec", "ruby", "-e", LOAD_PATHS])
            .current_dir(example_dir())
            .output()
            .expect("could not run bundle in the example app");
        assert!(
            output.status.success(),
            "the example app's bundle does not hold the specmap gem: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8_lossy(&output.stdout).trim().to_string()
    })
}
