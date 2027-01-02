mod support_e1;

use specmap_test_utilities::{specmap, specmap_bin};
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::Path;
use std::thread;
use support_e1::{git_init, no_env, temp_dir};

const MANIFEST: &str = r#"{"apiVersion":1,"map":null,"reason":null,"trackedFiles":["app/a.rb"],"specs":["spec/a_spec.rb","spec/b_spec.rb"],"inventory":{},"registries":{}}"#;
const PLAN: &str = r#"{"apiVersion":1,"run":{"id":"x","attempt":1,"commit":null},"mapId":"m","full":false,"fullReason":null,"selected":{"spec/b_spec.rb":[{"kind":"spec-changed"}]},"skipped":["spec/a_spec.rb"],"changedFiles":["spec/b_spec.rb"],"order":["spec/b_spec.rb"],"verdict":"running 1 of 2 specs"}"#;

fn project() -> tempfile::TempDir {
    let dir = temp_dir("specmap-server-");
    git_init(dir.path());
    std::fs::create_dir_all(dir.path().join("spec")).unwrap();
    std::fs::create_dir_all(dir.path().join("app")).unwrap();
    std::fs::write(dir.path().join("spec/a_spec.rb"), "a").unwrap();
    std::fs::write(dir.path().join("spec/b_spec.rb"), "b").unwrap();
    std::fs::write(dir.path().join("app/a.rb"), "x").unwrap();
    dir
}

fn env_with_key() -> BTreeMap<String, String> {
    BTreeMap::from([("SPECMAP_API_KEY".to_string(), "secret".to_string())])
}

fn closed_port_url() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    drop(listener);
    url
}

fn serve(responses: Vec<&'static str>) -> (String, thread::JoinHandle<Vec<String>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let handle = thread::spawn(move || {
        let mut requests = Vec::new();
        for body in responses {
            let (mut stream, _) = listener.accept().unwrap();
            let mut received = Vec::new();
            let mut buffer = [0u8; 65536];
            loop {
                let read = stream.read(&mut buffer).unwrap();
                received.extend_from_slice(&buffer[..read]);
                let text = String::from_utf8_lossy(&received).into_owned();
                let header_end = text.find("\r\n\r\n");
                let length = text
                    .to_ascii_lowercase()
                    .split("content-length: ")
                    .nth(1)
                    .and_then(|rest| {
                        rest.split("\r\n")
                            .next()
                            .and_then(|n| n.parse::<usize>().ok())
                    })
                    .unwrap_or(0);
                if let Some(end) = header_end
                    && received.len() >= end + 4 + length
                {
                    break;
                }
            }
            requests.push(String::from_utf8_lossy(&received).into_owned());
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            stream.write_all(response.as_bytes()).unwrap();
        }
        requests
    });
    (url, handle)
}

fn plan(
    root: &Path,
    args: &[&str],
    env: &BTreeMap<String, String>,
) -> specmap_test_utilities::CliResult {
    let mut command = vec!["plan"];
    command.extend_from_slice(args);
    specmap(&command, root, env)
}

#[test]
fn a_server_without_an_api_key_is_a_usage_error() {
    let dir = project();
    let result = plan(dir.path(), &["--server", "http://127.0.0.1:9"], &no_env());
    assert_eq!(result.exit_code, 2);
    assert!(
        result
            .stderr
            .contains("--server needs the API key in SPECMAP_API_KEY")
    );
}

#[test]
fn a_server_that_is_not_http_is_a_usage_error() {
    let dir = project();
    let result = plan(dir.path(), &["--server", "ftp://x"], &env_with_key());
    assert_eq!(result.exit_code, 2);
    assert!(result.stderr.contains("must be an http:// or https:// URL"));
}

#[test]
fn an_unreachable_server_gives_a_full_run_and_says_why() {
    let dir = project();
    let result = plan(
        dir.path(),
        &["--server", &closed_port_url()],
        &env_with_key(),
    );
    assert_eq!(result.exit_code, 0);
    assert_eq!(
        result.stdout.lines().collect::<Vec<_>>(),
        vec!["spec/a_spec.rb", "spec/b_spec.rb"]
    );
    assert!(
        result
            .stderr
            .contains("running 2 of 2 specs (the server could not answer: GET /v1/manifest")
    );
}

#[test]
fn the_server_url_can_come_from_the_environment() {
    let dir = project();
    let mut env = env_with_key();
    env.insert("SPECMAP_SERVER_URL".to_string(), closed_port_url());
    let result = plan(dir.path(), &[], &env);
    assert!(
        result
            .stderr
            .contains("running 2 of 2 specs (the server could not answer: GET /v1/manifest")
    );
}

#[test]
fn the_plan_lists_what_the_server_selected() {
    let dir = project();
    let (url, requests) = serve(vec![MANIFEST, PLAN]);
    let result = plan(dir.path(), &["--server", &url], &env_with_key());
    assert_eq!(result.exit_code, 0);
    assert_eq!(
        result.stdout.lines().collect::<Vec<_>>(),
        vec!["spec/b_spec.rb"]
    );
    let seen = requests.join().unwrap();
    assert!(seen[0].starts_with("GET /v1/manifest?branch=main "));
    assert!(seen[1].starts_with("POST /v1/plan "));
}

#[test]
fn every_request_carries_the_api_version_and_the_bearer_key() {
    let dir = project();
    let (url, requests) = serve(vec![MANIFEST, PLAN]);
    plan(dir.path(), &["--server", &url], &env_with_key());
    let seen = requests.join().unwrap().join("\n").to_ascii_lowercase();
    assert!(seen.contains("specmap-api-version: 1"));
    assert!(seen.contains("authorization: bearer secret"));
}

#[test]
fn the_plan_request_names_the_branch_the_specs_and_the_inventory() {
    let dir = project();
    let (url, requests) = serve(vec![MANIFEST, PLAN]);
    plan(
        dir.path(),
        &["--server", &url, "--server-branch", "release"],
        &env_with_key(),
    );
    let seen = requests.join().unwrap();
    let body: serde_json::Value =
        serde_json::from_str(seen[1].split("\r\n\r\n").nth(1).unwrap()).unwrap();
    assert_eq!(body["branch"], "release");
    assert_eq!(
        body["allSpecs"],
        serde_json::json!(["spec/a_spec.rb", "spec/b_spec.rb"])
    );
    assert!(body["inventory"]["app/a.rb"].is_string());
}

#[test]
fn a_dry_run_map_does_not_contact_the_server() {
    let dir = project();
    let result = specmap(
        &["map", "--dry-run", "--server", &closed_port_url()],
        dir.path(),
        &env_with_key(),
    );
    assert!(!result.stderr.contains("could not reach"));
}

#[test]
fn the_binary_is_built() {
    assert!(specmap_bin().exists());
}
