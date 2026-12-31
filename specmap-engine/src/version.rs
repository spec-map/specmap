use serde::Serialize;
use specmap_core::ruby_version::MINIMUM_RUBY;
use specmap_core::types::MAP_VERSION;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VersionReport {
    pub version: String,
    pub map_version: u32,
    pub minimum_ruby: String,
    pub platform: String,
    pub arch: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Runtime {
    pub platform: String,
    pub arch: String,
}

pub fn current_runtime() -> Runtime {
    Runtime {
        platform: std::env::consts::OS.to_string(),
        arch: std::env::consts::ARCH.to_string(),
    }
}

pub fn version_report(version: &str, runtime: Runtime) -> VersionReport {
    VersionReport {
        version: version.to_string(),
        map_version: MAP_VERSION,
        minimum_ruby: MINIMUM_RUBY.to_string(),
        platform: runtime.platform,
        arch: runtime.arch,
    }
}

pub fn version_line(name: &str, report: &VersionReport) -> String {
    format!(
        "{}/{} {}-{}",
        name, report.version, report.platform, report.arch
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn runtime() -> Runtime {
        Runtime {
            platform: "darwin".to_string(),
            arch: "arm64".to_string(),
        }
    }

    #[test]
    fn report_reads_every_value_from_its_single_source() {
        let report = version_report("0.1.0", runtime());

        assert_eq!(
            report,
            VersionReport {
                version: "0.1.0".to_string(),
                map_version: MAP_VERSION,
                minimum_ruby: MINIMUM_RUBY.to_string(),
                platform: "darwin".to_string(),
                arch: "arm64".to_string(),
            }
        );
    }

    #[test]
    fn report_serializes_with_camel_case_keys() {
        let json = serde_json::to_value(version_report("0.1.0", runtime())).unwrap();

        assert_eq!(json["mapVersion"], MAP_VERSION);
        assert_eq!(json["minimumRuby"], MINIMUM_RUBY);
    }

    #[test]
    fn line_is_the_one_line_version_name_first() {
        let line = version_line("specmap", &version_report("0.1.0", runtime()));

        assert_eq!(line, "specmap/0.1.0 darwin-arm64");
    }

    #[test]
    fn current_runtime_reads_the_platform_and_arch() {
        let runtime = current_runtime();

        assert_eq!(runtime.platform, std::env::consts::OS);
        assert_eq!(runtime.arch, std::env::consts::ARCH);
    }
}
