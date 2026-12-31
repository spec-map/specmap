use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const MAP_VERSION: u32 = 8;
pub const TRACE_PAYLOAD_VERSION: u32 = 1;

pub type Inventory = BTreeMap<String, String>;
pub type RegistrySnapshot = BTreeMap<String, Vec<String>>;
pub type Registries = BTreeMap<String, RegistrySnapshot>;
pub type FileLists = BTreeMap<String, Vec<String>>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum HistoryCommand {
    Record,
    Run,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub at: String,
    pub command: HistoryCommand,
    pub commit: Option<String>,
    pub full: bool,
    pub ran: usize,
    pub failed: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TestMap {
    pub version: u32,
    pub created_at: String,
    pub ruby_version: Option<String>,
    pub inventory: Inventory,
    pub root: Vec<String>,
    pub specs: FileLists,
    pub indirect_dependencies: FileLists,
    pub failed: Vec<String>,
    pub registries: Registries,
    pub history: Vec<HistoryEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MapCounts {
    pub fingerprints: usize,
    #[serde(rename = "boot-files")]
    pub boot_files: usize,
    pub dependencies: usize,
    #[serde(rename = "indirect-dependencies")]
    pub indirect_dependencies: usize,
    pub failed: usize,
    pub registries: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MapMeta {
    pub version: u32,
    pub created_at: String,
    pub tool_version: String,
    pub ruby_version: Option<String>,
    pub commit: Option<String>,
    pub counts: MapCounts,
    pub history: Vec<HistoryEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapDetails {
    pub tool_version: String,
    pub ruby_version: Option<String>,
    pub commit: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TracePayload {
    #[serde(default)]
    pub root: Vec<String>,
    #[serde(default)]
    pub specs: FileLists,
    #[serde(default)]
    pub indirect_dependencies: FileLists,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub failed: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub loaded_outside_specs: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub loaded_by_specs: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ruby_version: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub app_booted_before_tracer: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rspec_stopped_early: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rspec_inclusion_filter: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rspec_dry_run: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub native_tracer_missing: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub payload_version: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum SelectionReason {
    SpecChanged,
    DependencyChanged {
        files: Vec<String>,
    },
    NewSpec,
    Mandatory,
    PreviouslyFailed,
    ConstantMentioned {
        registry: String,
        constants: Vec<String>,
    },
    RouteChanged {
        files: Vec<String>,
    },
    FullRun {
        why: String,
    },
}

impl SelectionReason {
    pub fn priority(&self) -> u8 {
        match self {
            Self::PreviouslyFailed | Self::SpecChanged | Self::NewSpec => 0,
            Self::DependencyChanged { .. }
            | Self::RouteChanged { .. }
            | Self::ConstantMentioned { .. } => 1,
            Self::Mandatory => 2,
            Self::FullRun { .. } => 3,
        }
    }

    pub fn kind(&self) -> &'static str {
        match self {
            Self::SpecChanged => "spec-changed",
            Self::DependencyChanged { .. } => "dependency-changed",
            Self::NewSpec => "new-spec",
            Self::Mandatory => "mandatory",
            Self::PreviouslyFailed => "previously-failed",
            Self::ConstantMentioned { .. } => "constant-mentioned",
            Self::RouteChanged { .. } => "route-changed",
            Self::FullRun { .. } => "full-run",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Selection {
    pub full: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub full_reason: Option<String>,
    pub selected: BTreeMap<String, Vec<SelectionReason>>,
    pub skipped: Vec<String>,
    pub changed_files: Vec<String>,
}
