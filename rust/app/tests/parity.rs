//! End-to-end CLI and HTTP server parity tests comparing the Rust binary against the Node CLI.

use std::io::{BufRead, BufReader};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use http::{Method, Request, StatusCode};
use http_body_util::{BodyExt, Full};
use hyper::body::Bytes;
use hyper_util::client::legacy::Client;
use hyper_util::rt::TokioExecutor;
use serde_json::{Value, json};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("repo root")
        .to_path_buf()
}

fn rust_bin() -> &'static str {
    env!("CARGO_BIN_EXE_mock-runner")
}

fn free_port() -> u16 {
    let l = TcpListener::bind("127.0.0.1:0").expect("bind free port");
    l.local_addr().expect("local addr").port()
}

struct ChildGuard {
    child: Child,
}

impl Drop for ChildGuard {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn spawn_dev(is_rust: bool, config_arg: Option<&str>, api_port: u16, ui_port: u16) -> ChildGuard {
    let root = repo_root();
    let mut cmd = if is_rust {
        Command::new(rust_bin())
    } else {
        let mut c = Command::new("node");
        c.arg(root.join("bin/mock-runner.js"));
        c
    };
    cmd.current_dir(&root)
        .arg("dev")
        .args(config_arg)
        .arg("--api-port")
        .arg(api_port.to_string())
        .arg("--ui-port")
        .arg(ui_port.to_string())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    let mut child = cmd.spawn().expect("spawn dev server");
    let stdout = child.stdout.take().expect("stdout pipe");
    let mut reader = BufReader::new(stdout);
    let mut seen_api = false;
    let mut seen_ui = false;
    let deadline = Instant::now() + Duration::from_secs(10);

    while Instant::now() < deadline && !(seen_api && seen_ui) {
        let mut line = String::new();
        match reader.read_line(&mut line) {
            Ok(0) => break,
            Ok(_) => {
                if line.contains("API running at") {
                    seen_api = true;
                }
                if line.contains("EDITOR running at") {
                    seen_ui = true;
                }
            }
            Err(_) => break,
        }
    }

    assert!(
        seen_api && seen_ui,
        "server (rust={is_rust}) did not print ready banners in time"
    );
    // Drain stdout in background so server logging never blocks on a full pipe.
    std::thread::spawn(move || {
        let mut line = String::new();
        while reader.read_line(&mut line).unwrap_or(0) > 0 {
            line.clear();
        }
    });

    ChildGuard { child }
}

async fn http_call(
    method: Method,
    url: &str,
    headers: &[(&str, &str)],
    body: Option<&str>,
) -> (StatusCode, http::HeaderMap, Vec<u8>) {
    let client = Client::builder(TokioExecutor::new()).build_http::<Full<Bytes>>();
    let mut builder = Request::builder().method(method).uri(url);
    for (k, v) in headers {
        builder = builder.header(*k, *v);
    }
    let payload = body.map_or_else(Bytes::new, |s| Bytes::from(s.as_bytes().to_vec()));
    let req = builder.body(Full::new(payload)).expect("build request");
    let res = client.request(req).await.expect("send request");
    let status = res.status();
    let res_headers = res.headers().clone();
    let bytes = res
        .into_body()
        .collect()
        .await
        .expect("collect body")
        .to_bytes()
        .to_vec();
    (status, res_headers, bytes)
}

#[test]
fn cli_parity_against_node() {
    let root = repo_root();
    let cases: &[&[&str]] = &[
        &[],
        &["--help"],
        &["-h"],
        &["--version"],
        &["-V"],
        &["dev", "--help"],
        &["dev", "-h"],
        &["help", "dev"],
        &["help", ""],
        &["help", "unknown"],
        &["start"],
        &["--bogus"],
        &["dev", "bad.txt"],
        &["dev", "--api-port", "9000", "--ui-port", "9000"],
        &["dev", "a.json", "b.json"],
        &["dev", "--api-port"],
    ];

    for args in cases {
        let node_out = Command::new("node")
            .arg(root.join("bin/mock-runner.js"))
            .args(*args)
            .current_dir(&root)
            .output()
            .expect("run node");
        let rust_out = Command::new(rust_bin())
            .args(*args)
            .current_dir(&root)
            .output()
            .expect("run rust");

        assert_eq!(
            rust_out.status.code(),
            node_out.status.code(),
            "exit code mismatch for args {args:?}"
        );
        assert_eq!(
            String::from_utf8_lossy(&rust_out.stdout),
            String::from_utf8_lossy(&node_out.stdout),
            "stdout mismatch for args {args:?}"
        );
        assert_eq!(
            String::from_utf8_lossy(&rust_out.stderr),
            String::from_utf8_lossy(&node_out.stderr),
            "stderr mismatch for args {args:?}"
        );
    }
}

#[test]
fn kill_switches_fall_back_to_node() {
    let root = repo_root();
    let out = Command::new(rust_bin())
        .args(["dev", "nonexistent.json"])
        .env("RUST_ANYTHING_UNIT_API", "original")
        .current_dir(&root)
        .output()
        .expect("run with API kill switch");
    assert_eq!(out.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("Node.js"),
        "expected Node fallback output with RUST_ANYTHING_UNIT_API=original, got: {stderr}"
    );
}

#[tokio::test]
async fn end_to_end_http_and_ui_parity_with_node() {
    let node_api = free_port();
    let node_ui = free_port();
    let rust_api = free_port();
    let rust_ui = free_port();

    let _node = spawn_dev(false, Some("src/mocks/mock.json"), node_api, node_ui);
    let _rust = spawn_dev(true, Some("src/mocks/mock.json"), rust_api, rust_ui);

    // 1. Editor metadata and initial config parity
    let (ns, _, nb) = http_call(
        Method::GET,
        &format!("http://127.0.0.1:{node_ui}/__api-port"),
        &[],
        None,
    )
    .await;
    let (rs, rh, rb) = http_call(
        Method::GET,
        &format!("http://127.0.0.1:{rust_ui}/__api-port"),
        &[],
        None,
    )
    .await;
    assert_eq!(ns, StatusCode::OK);
    assert_eq!(rs, StatusCode::OK);
    assert!(rh.contains_key("ratelimit"));
    assert!(rh.contains_key("ratelimit-policy"));
    assert_eq!(
        serde_json::from_slice::<Value>(&nb).unwrap(),
        json!({ "port": node_api })
    );
    assert_eq!(
        serde_json::from_slice::<Value>(&rb).unwrap(),
        json!({ "port": rust_api })
    );

    let (_, _, node_cfg) = http_call(
        Method::GET,
        &format!("http://127.0.0.1:{node_ui}/__config"),
        &[],
        None,
    )
    .await;
    let (_, _, rust_cfg) = http_call(
        Method::GET,
        &format!("http://127.0.0.1:{rust_ui}/__config"),
        &[],
        None,
    )
    .await;
    assert_eq!(
        serde_json::from_slice::<Value>(&rust_cfg).unwrap(),
        serde_json::from_slice::<Value>(&node_cfg).unwrap()
    );

    // 2. Static editor UI assets parity
    for path in ["/", "/requests", "/style.css", "/editor.js", "/requests.js", "/theme.js"] {
        let (ns, _, nb) = http_call(
            Method::GET,
            &format!("http://127.0.0.1:{node_ui}{path}"),
            &[],
            None,
        )
        .await;
        let (rs, _, rb) = http_call(
            Method::GET,
            &format!("http://127.0.0.1:{rust_ui}{path}"),
            &[],
            None,
        )
        .await;
        assert_eq!(rs, ns, "status mismatch for editor path {path}");
        assert_eq!(rb, nb, "static asset mismatch for editor path {path}");
    }

    // 3. Live config update via POST /__config
    let deterministic_config = json!({
        "GET /exact": {
            "behavior": { "successRate": 100 },
            "responses": {
                "success": { "statusCode": 201, "body": { "ok": true, "kind": "exact" } }
            }
        },
        "GET /users/:id/posts/:postId": {
            "behavior": { "successRate": 100 },
            "responses": {
                "success": { "statusCode": 200, "body": { "user": "{{ params.id }}", "post": "{{ params.postId }}" } }
            }
        },
        "POST /echo": {
            "behavior": { "successRate": 100 },
            "responses": {
                "success": { "statusCode": 200, "body": { "saved": true } }
            }
        },
        "GET /always-fail": {
            "behavior": { "successRate": 0 },
            "responses": {
                "success": { "statusCode": 200, "body": { "ok": true } },
                "errors": [{ "statusCode": 503, "body": { "error": "unavailable" } }]
            }
        },
        "GET /no-body": {
            "behavior": { "successRate": 100 },
            "responses": {
                "success": { "statusCode": 200 }
            }
        },
        "GET /delayed": {
            "behavior": { "successRate": 100, "delay": 120 },
            "responses": {
                "success": { "statusCode": 200, "body": { "delayed": true } }
            }
        },
        "DELETE": [
            {
                "/legacy/:item": {
                    "behavior": { "successRate": 100 },
                    "responses": {
                        "success": { "statusCode": 200, "body": { "deleted": "{{ params.item }}" } }
                    }
                }
            }
        ]
    });
    let cfg_str = deterministic_config.to_string();
    for ui_port in [node_ui, rust_ui] {
        let (s, _, b) = http_call(
            Method::POST,
            &format!("http://127.0.0.1:{ui_port}/__config"),
            &[("content-type", "application/json")],
            Some(&cfg_str),
        )
        .await;
        assert_eq!(s, StatusCode::OK);
        assert_eq!(
            serde_json::from_slice::<Value>(&b).unwrap(),
            json!({ "ok": true })
        );
    }

    // 4. API endpoints, headers, delay, params, 404 parity
    let api_requests: Vec<(Method, &str, Option<&str>)> = vec![
        (Method::GET, "/exact", None),
        (
            Method::GET,
            "/users/alice%20bob/posts/99?filter=active",
            None,
        ),
        (Method::GET, "/users/%E0%A4%A/posts/7", None),
        (Method::POST, "/echo", Some(r#"{"hello":"world"}"#)),
        (Method::GET, "/always-fail", None),
        (Method::GET, "/no-body", None),
        (Method::DELETE, "/legacy/widget-1", None),
        (Method::GET, "/does-not-exist", None),
    ];

    for (method, path, body) in api_requests {
        let headers: &[(&str, &str)] = if body.is_some() {
            &[("content-type", "application/json")]
        } else {
            &[]
        };
        let (ns, nh, nb) = http_call(
            method.clone(),
            &format!("http://127.0.0.1:{node_api}{path}"),
            headers,
            body,
        )
        .await;
        let (rs, rh, rb) = http_call(
            method.clone(),
            &format!("http://127.0.0.1:{rust_api}{path}"),
            headers,
            body,
        )
        .await;

        assert_eq!(rs, ns, "status mismatch for {method} {path}");
        assert_eq!(
            serde_json::from_slice::<Value>(&rb).unwrap(),
            serde_json::from_slice::<Value>(&nb).unwrap(),
            "body mismatch for {method} {path}"
        );
        for hdr in [
            "access-control-allow-origin",
            "x-content-type-options",
            "x-frame-options",
            "cross-origin-opener-policy",
            "cross-origin-resource-policy",
            "referrer-policy",
            "strict-transport-security",
        ] {
            assert_eq!(
                rh.get(hdr).map(|v| v.to_str().unwrap()),
                nh.get(hdr).map(|v| v.to_str().unwrap()),
                "header {hdr} mismatch for {method} {path}"
            );
        }
    }

    // 5. Delay verification
    let t0 = Instant::now();
    let (ds, _, db) = http_call(
        Method::GET,
        &format!("http://127.0.0.1:{rust_api}/delayed"),
        &[],
        None,
    )
    .await;
    assert_eq!(ds, StatusCode::OK);
    assert_eq!(
        serde_json::from_slice::<Value>(&db).unwrap(),
        json!({ "delayed": true })
    );
    assert!(
        t0.elapsed() >= Duration::from_millis(100),
        "expected >= 100ms delay"
    );

    // 6. Request logs parity & clearing
    let (_, _, nl) = http_call(
        Method::GET,
        &format!("http://127.0.0.1:{node_ui}/__logs"),
        &[],
        None,
    )
    .await;
    let (_, _, rl) = http_call(
        Method::GET,
        &format!("http://127.0.0.1:{rust_ui}/__logs"),
        &[],
        None,
    )
    .await;
    let node_logs = serde_json::from_slice::<Value>(&nl).unwrap()["logs"]
        .as_array()
        .unwrap()
        .clone();
    let rust_logs = serde_json::from_slice::<Value>(&rl).unwrap()["logs"]
        .as_array()
        .unwrap()
        .clone();
    // Node saw 8 requests; Rust saw 8 + 1 delayed request = 9. Compare the 8 matching ones (index 1.. on Rust).
    assert_eq!(node_logs.len(), 8);
    assert_eq!(rust_logs.len(), 9);
    for (r_log, n_log) in rust_logs.iter().skip(1).zip(node_logs.iter()) {
        for field in [
            "method",
            "path",
            "matchedRoute",
            "statusCode",
            "statusText",
            "resultType",
            "matchType",
            "params",
            "query",
            "requestBody",
            "responseBody",
        ] {
            assert_eq!(r_log[field], n_log[field], "log field {field} mismatch");
        }
    }

    let (dels, _, delb) = http_call(
        Method::DELETE,
        &format!("http://127.0.0.1:{rust_ui}/__logs"),
        &[],
        None,
    )
    .await;
    assert_eq!(dels, StatusCode::OK);
    assert_eq!(
        serde_json::from_slice::<Value>(&delb).unwrap(),
        json!({ "ok": true })
    );
    let (_, _, rl_after) = http_call(
        Method::GET,
        &format!("http://127.0.0.1:{rust_ui}/__logs"),
        &[],
        None,
    )
    .await;
    assert_eq!(
        serde_json::from_slice::<Value>(&rl_after).unwrap(),
        json!({ "logs": [] })
    );
}

#[tokio::test]
async fn default_config_matches_node_when_no_file_given() {
    let node_api = free_port();
    let node_ui = free_port();
    let rust_api = free_port();
    let rust_ui = free_port();

    let _node = spawn_dev(false, None, node_api, node_ui);
    let _rust = spawn_dev(true, None, rust_api, rust_ui);

    let (_, _, nb) = http_call(
        Method::GET,
        &format!("http://127.0.0.1:{node_ui}/__config"),
        &[],
        None,
    )
    .await;
    let (_, _, rb) = http_call(
        Method::GET,
        &format!("http://127.0.0.1:{rust_ui}/__config"),
        &[],
        None,
    )
    .await;
    assert_eq!(
        serde_json::from_slice::<Value>(&rb).unwrap(),
        serde_json::from_slice::<Value>(&nb).unwrap()
    );
}
