use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use tempfile::TempDir;

pub struct RspecMarker {
    pub env: BTreeMap<String, String>,
    file: PathBuf,
    _dir: TempDir,
}

impl RspecMarker {
    pub fn started(&self) -> Option<Vec<String>> {
        fs::read_to_string(&self.file)
            .ok()
            .map(|text| text.split('\0').map(str::to_string).collect())
    }

    pub fn clear(&self) {
        let _ = fs::remove_file(&self.file);
    }
}

pub fn rspec_marker() -> RspecMarker {
    let dir = tempfile::Builder::new()
        .prefix("specmap-marker-")
        .tempdir()
        .unwrap();
    let file = dir.path().join("rspec-started");
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/support/rspec-marker.rb");
    let inherited = std::env::var("RUBYOPT").unwrap_or_default();
    let rubyopt = [inherited, format!("-r{script}")]
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    let env = BTreeMap::from([
        (
            "SPECMAP_RSPEC_MARKER".to_string(),
            file.to_string_lossy().into_owned(),
        ),
        ("RUBYOPT".to_string(), rubyopt),
    ]);
    RspecMarker {
        env,
        file,
        _dir: dir,
    }
}
