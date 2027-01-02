use crate::git::head_commit;
use crate::inventory::build_inventory_with_stats;
use crate::log::{Logger, Topic};
use crate::project::{ProjectState, TracedOutcome};
use crate::registry_files::registry_hits;
use crate::root::git_project;
use crate::route_files::route_hit;
use crate::rspec::discover_specs;
use crate::ruby::{RUBY_PROBE_LIMIT, probe_ruby_version};
use anyhow::{Context, Result, anyhow, bail};
use serde::Deserialize;
use serde_json::{Value, json};
use specmap_config::{Config, config_text_without_env, load_config};
use specmap_core::selection::full_run;
use specmap_core::types::{
    Inventory, MAP_VERSION, Registries, Selection, TRACE_PAYLOAD_VERSION, TestMap, TracePayload,
};
use std::collections::BTreeMap;
use std::path::Path;
use std::time::Duration;

pub const API_VERSION: &str = "1";
pub const API_VERSION_HEADER: &str = "Specmap-Api-Version";
pub const DEFAULT_BRANCH: &str = "main";
pub const URL_VARIABLE: &str = "SPECMAP_SERVER_URL";
pub const KEY_VARIABLE: &str = "SPECMAP_API_KEY";
pub const BRANCH_VARIABLE: &str = "SPECMAP_SERVER_BRANCH";
const REQUEST_TIMEOUT: Duration = Duration::from_secs(60);
const ATTEMPTS: u32 = 4;
const FIRST_BACKOFF: Duration = Duration::from_millis(500);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServerSettings {
    pub url: String,
    pub api_key: String,
    pub branch: String,
}

impl ServerSettings {
    pub fn resolve(
        url: Option<&str>,
        api_key: Option<&str>,
        branch: Option<&str>,
    ) -> Result<Option<Self>> {
        let Some(url) = url.filter(|value| !value.trim().is_empty()) else {
            return Ok(None);
        };
        let api_key = api_key
            .filter(|value| !value.is_empty())
            .ok_or_else(|| anyhow!("--server needs the API key in {KEY_VARIABLE}"))?;
        if !(url.starts_with("http://") || url.starts_with("https://")) {
            bail!("--server must be an http:// or https:// URL, not {url}");
        }
        Ok(Some(Self {
            url: url.trim_end_matches('/').to_string(),
            api_key: api_key.to_string(),
            branch: branch
                .filter(|value| !value.is_empty())
                .unwrap_or(DEFAULT_BRANCH)
                .to_string(),
        }))
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ManifestResponse {
    #[serde(default)]
    tracked_files: Vec<String>,
    #[serde(default)]
    specs: Vec<String>,
    #[serde(default)]
    inventory: Inventory,
    #[serde(default)]
    registries: Registries,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Receipt {
    pub map_id: String,
    pub version: u64,
}

pub struct ServerPlan {
    pub all_specs: Vec<String>,
    pub selection: Selection,
    pub answered_by_server: bool,
}

fn retryable_status(status: u16) -> bool {
    matches!(status, 502..=504 | 520..=530)
}

enum Attempt {
    Done(Value),
    Retry(anyhow::Error),
    Fail(anyhow::Error),
}

fn request(
    settings: &ServerSettings,
    method: &str,
    path: &str,
    body: Option<&Value>,
) -> Result<Value> {
    request_with_backoff(settings, method, path, body, FIRST_BACKOFF)
}

fn request_with_backoff(
    settings: &ServerSettings,
    method: &str,
    path: &str,
    body: Option<&Value>,
    first_backoff: Duration,
) -> Result<Value> {
    let mut backoff = first_backoff;
    let mut last = anyhow!("no attempt was made");
    for attempt in 1..=ATTEMPTS {
        match attempt_once(settings, method, path, body) {
            Attempt::Done(value) => return Ok(value),
            Attempt::Fail(error) => return Err(error),
            Attempt::Retry(error) => last = error,
        }
        if attempt < ATTEMPTS {
            std::thread::sleep(backoff);
            backoff *= 2;
        }
    }
    Err(last)
}

fn send(
    settings: &ServerSettings,
    method: &str,
    path: &str,
    body: Option<&Value>,
) -> std::result::Result<ureq::http::Response<ureq::Body>, ureq::Error> {
    let url = format!("{}{path}", settings.url);
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(REQUEST_TIMEOUT))
        .http_status_as_error(false)
        .build()
        .into();
    let authorization = format!("Bearer {}", settings.api_key);
    match (method, body) {
        ("POST", Some(body)) => agent
            .post(&url)
            .header(API_VERSION_HEADER, API_VERSION)
            .header("Authorization", &authorization)
            .header("Content-Type", "application/json")
            .send(serde_json::to_vec(body).unwrap_or_default()),
        _ => agent
            .get(&url)
            .header(API_VERSION_HEADER, API_VERSION)
            .header("Authorization", &authorization)
            .call(),
    }
}

fn attempt_once(
    settings: &ServerSettings,
    method: &str,
    path: &str,
    body: Option<&Value>,
) -> Attempt {
    let response = match send(settings, method, path, body) {
        Ok(response) => response,
        Err(error) => {
            return Attempt::Retry(anyhow!(
                "{method} {path} could not reach {}: {error}",
                settings.url
            ));
        }
    };
    let status = response.status().as_u16();
    let text = match response.into_body().read_to_string() {
        Ok(text) => text,
        Err(error) => {
            return Attempt::Retry(anyhow!(
                "{method} {path} returned an unreadable body: {error}"
            ));
        }
    };
    if (200..300).contains(&status) {
        return match serde_json::from_str(&text) {
            Ok(value) => Attempt::Done(value),
            Err(error) => Attempt::Fail(anyhow!("{method} {path} returned invalid JSON: {error}")),
        };
    }
    let error = anyhow!(
        "{method} {path} answered {status}: {}",
        error_message(&text)
    );
    if retryable_status(status) {
        Attempt::Retry(error)
    } else {
        Attempt::Fail(error)
    }
}

fn error_message(text: &str) -> String {
    serde_json::from_str::<Value>(text)
        .ok()
        .and_then(|value| value["error"]["message"].as_str().map(str::to_string))
        .unwrap_or_else(|| text.chars().take(200).collect())
}

fn query_value(value: &str) -> String {
    value
        .bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (byte as char).to_string()
            }
            other => format!("%{other:02X}"),
        })
        .collect()
}

fn fetch_manifest(settings: &ServerSettings) -> Result<ManifestResponse> {
    let path = format!("/v1/manifest?branch={}", query_value(&settings.branch));
    let value = request(settings, "GET", &path, None)?;
    serde_json::from_value(value).context("GET /v1/manifest returned an unexpected shape")
}

fn stub_map(manifest: &ManifestResponse) -> TestMap {
    TestMap {
        version: MAP_VERSION,
        created_at: String::new(),
        ruby_version: None,
        inventory: manifest.inventory.clone(),
        root: manifest.tracked_files.clone(),
        specs: manifest
            .specs
            .iter()
            .map(|spec| (spec.clone(), vec![]))
            .collect(),
        indirect_dependencies: BTreeMap::new(),
        failed: vec![],
        registries: manifest.registries.clone(),
        history: vec![],
    }
}

struct PlanInputs<'a> {
    root: &'a Path,
    config: &'a Config,
    settings: &'a ServerSettings,
    all_specs: &'a [String],
}

fn plan_request(inputs: &PlanInputs, manifest: &ManifestResponse) -> Result<Value> {
    let (inventory, _) =
        build_inventory_with_stats(inputs.root, inputs.config, &manifest.tracked_files)?;
    let ruby_version = probe_ruby_version(inputs.root, &inputs.config.env, RUBY_PROBE_LIMIT).ok();
    let map = stub_map(manifest);
    let registries: Vec<Value> = registry_hits(inputs.root, inputs.config, Some(&map), &inventory)
        .into_iter()
        .map(|hit| json!({"file": hit.file, "constants": hit.constants, "mentioning": hit.mentioning}))
        .collect();
    let routes = route_hit(inputs.root, inputs.config, Some(&map), &inventory)
        .map(|hit| json!({"files": hit.files, "mentioning": hit.mentioning}));
    Ok(json!({
        "branch": inputs.settings.branch,
        "run": {
            "id": std::env::var("GITHUB_RUN_ID").unwrap_or_else(|_| "local".to_string()),
            "attempt": 1,
            "commit": head_commit(inputs.root)
        },
        "config": config_text_without_env(inputs.root)?,
        "rubyVersion": ruby_version,
        "inventory": inventory,
        "allSpecs": inputs.all_specs,
        "registries": registries,
        "routes": routes
    }))
}

fn selection_from_server(inputs: &PlanInputs, log: &dyn Logger) -> Result<Selection> {
    let manifest = fetch_manifest(inputs.settings)?;
    log.info(
        Some(Topic::Server),
        &format!(
            "Server manifest for {}: {} tracked files, {} specs",
            inputs.settings.branch,
            manifest.tracked_files.len(),
            manifest.specs.len()
        ),
    );
    let body = plan_request(inputs, &manifest)?;
    let answer = request(inputs.settings, "POST", "/v1/plan", Some(&body))?;
    serde_json::from_value(answer).context("POST /v1/plan returned an unexpected shape")
}

pub fn plan_through_server(
    root_flag: &str,
    settings: &ServerSettings,
    log: &dyn Logger,
) -> Result<ServerPlan> {
    let root = git_project(root_flag)?;
    let config = load_config(&root)?;
    log.attach(&root);
    let all_specs = discover_specs(&root, &config)?;
    let inputs = PlanInputs {
        root: &root,
        config: &config,
        settings,
        all_specs: &all_specs,
    };
    match selection_from_server(&inputs, log) {
        Ok(selection) => Ok(ServerPlan {
            all_specs,
            selection,
            answered_by_server: true,
        }),
        Err(error) => {
            let why = format!("the server could not answer: {error:#}");
            log.warn(Some(Topic::Server), &format!("Full run: {why}"));
            let selection = full_run(&all_specs, &why, vec![]);
            Ok(ServerPlan {
                all_specs,
                selection,
                answered_by_server: false,
            })
        }
    }
}

fn trace_value(trace: &TracePayload) -> Result<Value> {
    let mut value = serde_json::to_value(trace)?;
    value["payload_version"] = json!(TRACE_PAYLOAD_VERSION);
    Ok(value)
}

pub fn recording_body(
    state: &ProjectState,
    outcome: &TracedOutcome,
    branch: &str,
) -> Result<Value> {
    Ok(json!({
        "branch": branch,
        "trace": trace_value(&outcome.result.trace)?,
        "inventory": outcome.next.inventory,
        "registries": outcome.next.registries,
        "fullRun": true,
        "ran": state.all_specs,
        "failed": outcome.next.failed,
        "existingSpecs": state.all_specs,
        "command": "record",
        "commit": head_commit(&state.root)
    }))
}

pub fn upload_recording(
    settings: &ServerSettings,
    state: &ProjectState,
    outcome: &TracedOutcome,
    log: &dyn Logger,
) -> Result<Receipt> {
    let body = recording_body(state, outcome, &settings.branch)?;
    let answer = request(settings, "POST", "/v1/recordings", Some(&body)).map_err(|error| {
        anyhow!("the recording was not uploaded and the server's map is unchanged: {error:#}")
    })?;
    let receipt: Receipt = serde_json::from_value(answer)
        .context("POST /v1/recordings returned an unexpected shape")?;
    log.info(
        Some(Topic::Server),
        &format!(
            "Uploaded the recording for {}: map {} at pointer version {}",
            settings.branch, receipt.map_id, receipt.version
        ),
    );
    Ok(receipt)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::thread;

    fn settings_for(url: &str) -> ServerSettings {
        ServerSettings {
            url: url.to_string(),
            api_key: "key".to_string(),
            branch: "main".to_string(),
        }
    }

    fn serve_once(status: u16, body: &'static str) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut buffer = [0u8; 8192];
            let _ = stream.read(&mut buffer);
            let response = format!(
                "HTTP/1.1 {status} X\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            stream.write_all(response.as_bytes()).unwrap();
        });
        format!("http://{address}")
    }

    fn serve_sequence(replies: Vec<(u16, &'static str)>) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        thread::spawn(move || {
            for (status, body) in replies {
                let Ok((mut stream, _)) = listener.accept() else {
                    return;
                };
                let mut buffer = [0u8; 8192];
                let _ = stream.read(&mut buffer);
                let response = format!(
                    "HTTP/1.1 {status} X\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = stream.write_all(response.as_bytes());
            }
        });
        format!("http://{address}")
    }

    fn quickly(settings: &ServerSettings, path: &str) -> Result<Value> {
        request_with_backoff(settings, "GET", path, None, Duration::from_millis(1))
    }

    #[test]
    fn a_gateway_error_is_retried_until_the_server_answers() {
        let url = serve_sequence(vec![
            (530, "tunnel"),
            (502, "bad gateway"),
            (200, r#"{"ok":true}"#),
        ]);
        let value = quickly(&settings_for(&url), "/v1/manifest?branch=main").unwrap();
        assert_eq!(value["ok"], json!(true));
    }

    #[test]
    fn a_client_error_is_not_retried() {
        let url = serve_sequence(vec![
            (401, r#"{"error":{"message":"bad key"}}"#),
            (200, r#"{"ok":true}"#),
        ]);
        let error = quickly(&settings_for(&url), "/v1/manifest?branch=main").unwrap_err();
        assert_eq!(
            error.to_string(),
            "GET /v1/manifest?branch=main answered 401: bad key"
        );
    }

    #[test]
    fn the_last_error_is_reported_when_every_attempt_fails() {
        let url = serve_sequence(vec![(503, "a"), (503, "b"), (503, "c"), (503, "d")]);
        let error = quickly(&settings_for(&url), "/v1/health").unwrap_err();
        assert_eq!(error.to_string(), "GET /v1/health answered 503: d");
    }

    #[test]
    fn only_gateway_statuses_are_retryable() {
        assert!(retryable_status(530));
        assert!(retryable_status(502));
        assert!(!retryable_status(500));
        assert!(!retryable_status(409));
        assert!(!retryable_status(401));
    }

    #[test]
    fn no_url_means_no_server() {
        assert_eq!(
            ServerSettings::resolve(None, Some("k"), None).unwrap(),
            None
        );
        assert_eq!(
            ServerSettings::resolve(Some("  "), Some("k"), None).unwrap(),
            None
        );
    }

    #[test]
    fn a_url_without_a_key_is_refused() {
        let error = ServerSettings::resolve(Some("http://x"), None, None).unwrap_err();
        assert_eq!(
            error.to_string(),
            "--server needs the API key in SPECMAP_API_KEY"
        );
    }

    #[test]
    fn a_url_that_is_not_http_is_refused() {
        let error = ServerSettings::resolve(Some("ftp://x"), Some("k"), None).unwrap_err();
        assert_eq!(
            error.to_string(),
            "--server must be an http:// or https:// URL, not ftp://x"
        );
    }

    #[test]
    fn the_branch_defaults_to_main_and_the_url_loses_its_trailing_slash() {
        let settings = ServerSettings::resolve(Some("https://a.example/"), Some("k"), None)
            .unwrap()
            .unwrap();
        assert_eq!(
            settings,
            ServerSettings {
                url: "https://a.example".to_string(),
                api_key: "k".to_string(),
                branch: "main".to_string()
            }
        );
    }

    #[test]
    fn a_branch_is_escaped_in_the_query() {
        assert_eq!(query_value("feat/a b"), "feat%2Fa%20b");
    }

    #[test]
    fn an_error_body_gives_its_message() {
        assert_eq!(
            error_message(
                r#"{"apiVersion":1,"error":{"code":"unauthorized","message":"bad key"}}"#
            ),
            "bad key"
        );
    }

    #[test]
    fn a_non_json_error_body_is_cut_to_200_characters() {
        assert_eq!(error_message(&"x".repeat(500)).len(), 200);
    }

    #[test]
    fn a_response_with_a_non_2xx_status_is_an_error_with_the_server_message() {
        let url = serve_once(
            401,
            r#"{"apiVersion":1,"error":{"code":"unauthorized","message":"bad key"}}"#,
        );
        let error =
            request(&settings_for(&url), "GET", "/v1/manifest?branch=main", None).unwrap_err();
        assert_eq!(
            error.to_string(),
            "GET /v1/manifest?branch=main answered 401: bad key"
        );
    }

    #[test]
    fn a_manifest_is_read_from_the_server() {
        let url = serve_once(
            200,
            r#"{"apiVersion":1,"map":null,"reason":"no map","trackedFiles":[],"specs":[],"inventory":{},"registries":{}}"#,
        );
        let manifest = fetch_manifest(&settings_for(&url)).unwrap();
        assert_eq!(manifest.tracked_files, Vec::<String>::new());
    }

    #[test]
    fn a_server_that_is_not_listening_cannot_be_reached() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        drop(listener);
        let error = request(&settings_for(&url), "GET", "/v1/health", None).unwrap_err();
        assert!(
            error
                .to_string()
                .starts_with("GET /v1/health could not reach")
        );
    }

    #[test]
    fn a_trace_is_sent_with_the_payload_version_this_specmap_reads() {
        let value = trace_value(&TracePayload::default()).unwrap();
        assert_eq!(value["payload_version"], json!(TRACE_PAYLOAD_VERSION));
    }

    #[test]
    fn a_plan_answer_becomes_a_selection() {
        let value: Value = serde_json::from_str(
            r#"{"apiVersion":1,"run":{"id":"1"},"mapId":null,"full":false,"fullReason":null,
            "selected":{"spec/a_spec.rb":[{"kind":"spec-changed"}]},"skipped":["spec/b_spec.rb"],
            "changedFiles":["spec/a_spec.rb"],"order":["spec/a_spec.rb"],"verdict":"running 1 of 2 specs"}"#,
        )
        .unwrap();
        let selection: Selection = serde_json::from_value(value).unwrap();
        assert_eq!(selection.skipped, vec!["spec/b_spec.rb".to_string()]);
    }
}
