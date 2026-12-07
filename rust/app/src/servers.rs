//! Axum HTTP servers for the Mock API (`--api-port`) and Editor UI (`--ui-port`).

use std::collections::HashMap;
use std::net::{IpAddr, SocketAddr};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use axum::Router;
use axum::body::Bytes;
use axum::extract::{ConnectInfo, State};
use axum::http::{HeaderMap, HeaderName, HeaderValue, Method, StatusCode, Uri};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{any, get};
use serde_json::{Map, Value, json};
use tokio::net::TcpListener;
use tower_http::cors::CorsLayer;

use api_rs::port::mock_handler::{
    evaluate_mock_request, get_status_text, normalize_method, to_log_value,
};

const INDEX_HTML: &str = include_str!("../../../src/editor/public/index.html");
const REQUESTS_HTML: &str = include_str!("../../../src/editor/public/requests.html");
const STYLE_CSS: &str = include_str!("../../../src/editor/public/style.css");
const EDITOR_JS: &str = include_str!("../../../src/editor/public/editor.js");
const EDITOR2_JS: &str = include_str!("../../../src/editor/public/editor2.js");
const REQUESTS_JS: &str = include_str!("../../../src/editor/public/requests.js");
const THEME_JS: &str = include_str!("../../../src/editor/public/theme.js");

const HELMET_CSP: &str = "default-src 'self';base-uri 'self';font-src 'self' https: data:;form-action 'self';frame-ancestors 'self';img-src 'self' data:;object-src 'none';script-src 'self';script-src-attr 'none';style-src 'self' https: 'unsafe-inline';upgrade-insecure-requests";

const RATE_LIMIT_WINDOW: Duration = Duration::from_secs(60);
const RATE_LIMIT_MAX: u32 = 300;

#[derive(Clone)]
struct EditorState {
    api_port: u16,
    limiter: Arc<Mutex<HashMap<IpAddr, (Instant, u32)>>>,
}

/// Binds and runs both the API server and Editor UI server concurrently.
pub fn run_servers(api_port: u16, ui_port: u16) -> Result<(), String> {
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .map_err(|e| format!("Failed to create Tokio runtime: {e}"))?;

    rt.block_on(async move {
        let api_listener = bind_listener(api_port).await?;
        let ui_listener = bind_listener(ui_port).await?;

        let actual_api_port = api_listener
            .local_addr()
            .map(|a| a.port())
            .unwrap_or(api_port);
        let actual_ui_port = ui_listener
            .local_addr()
            .map(|a| a.port())
            .unwrap_or(ui_port);

        let api_app = Router::new()
            .fallback(any(handle_api_fallback))
            .layer(middleware::from_fn(helmet_headers))
            .layer(CorsLayer::permissive());

        let editor_state = EditorState {
            api_port: actual_api_port,
            limiter: Arc::new(Mutex::new(HashMap::new())),
        };

        let editor_app = Router::new()
            .route("/", get(serve_index))
            .route("/index.html", get(serve_index))
            .route("/requests", get(serve_requests_html))
            .route("/requests.html", get(serve_requests_html))
            .route("/style.css", get(serve_style_css))
            .route("/editor.js", get(serve_editor_js))
            .route("/editor2.js", get(serve_editor2_js))
            .route("/requests.js", get(serve_requests_js))
            .route("/theme.js", get(serve_theme_js))
            .route("/__api-port", get(get_api_port))
            .route("/__config", get(get_config).post(post_config))
            .route("/__logs", get(get_logs).delete(delete_logs))
            .layer(middleware::from_fn_with_state(
                editor_state.clone(),
                rate_limit_middleware,
            ))
            .with_state(editor_state);

        println!("➜ API running at   http://localhost:{actual_api_port}");
        println!("➜ EDITOR running at   http://localhost:{actual_ui_port}");

        tokio::select! {
            res = axum::serve(api_listener, api_app.into_make_service_with_connect_info::<SocketAddr>()) => {
                res.map_err(|e| format!("API server error: {e}"))
            }
            res = axum::serve(ui_listener, editor_app.into_make_service_with_connect_info::<SocketAddr>()) => {
                res.map_err(|e| format!("Editor server error: {e}"))
            }
            _ = tokio::signal::ctrl_c() => {
                Ok(())
            }
        }
    })
}

async fn bind_listener(port: u16) -> Result<TcpListener, String> {
    let v6_addr = SocketAddr::from(([0, 0, 0, 0, 0, 0, 0, 0], port));
    match TcpListener::bind(v6_addr).await {
        Ok(l) => Ok(l),
        Err(_) => {
            let v4_addr = SocketAddr::from(([0, 0, 0, 0], port));
            TcpListener::bind(v4_addr)
                .await
                .map_err(|e| format!("Failed to bind port {port}: {e}"))
        }
    }
}

async fn helmet_headers(req: axum::extract::Request, next: Next) -> Response {
    let mut res = next.run(req).await;
    let headers = res.headers_mut();
    let pairs = [
        ("content-security-policy", HELMET_CSP),
        ("cross-origin-opener-policy", "same-origin"),
        ("cross-origin-resource-policy", "same-origin"),
        ("origin-agent-cluster", "?1"),
        ("referrer-policy", "no-referrer"),
        (
            "strict-transport-security",
            "max-age=31536000; includeSubDomains",
        ),
        ("x-content-type-options", "nosniff"),
        ("x-dns-prefetch-control", "off"),
        ("x-download-options", "noopen"),
        ("x-frame-options", "SAMEORIGIN"),
        ("x-permitted-cross-domain-policies", "none"),
        ("x-xss-protection", "0"),
    ];
    for (k, v) in pairs {
        if let (Ok(name), Ok(val)) = (
            HeaderName::from_bytes(k.as_bytes()),
            HeaderValue::from_str(v),
        ) {
            headers.insert(name, val);
        }
    }
    res
}

async fn rate_limit_middleware(
    State(state): State<EditorState>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    req: axum::extract::Request,
    next: Next,
) -> Response {
    let now = Instant::now();
    let (allowed, remaining, reset_secs) = {
        let mut map = state.limiter.lock().unwrap_or_else(|e| e.into_inner());
        let entry = map.entry(addr.ip()).or_insert((now, 0));
        if now.duration_since(entry.0) >= RATE_LIMIT_WINDOW {
            *entry = (now, 0);
        }
        entry.1 += 1;
        let reset = RATE_LIMIT_WINDOW
            .saturating_sub(now.duration_since(entry.0))
            .as_secs()
            .max(1);
        if entry.1 > RATE_LIMIT_MAX {
            (false, 0, reset)
        } else {
            (true, RATE_LIMIT_MAX - entry.1, reset)
        }
    };

    let mut res = if allowed {
        next.run(req).await
    } else {
        (
            StatusCode::TOO_MANY_REQUESTS,
            "Too many requests, please try again later.",
        )
            .into_response()
    };

    let headers = res.headers_mut();
    if let Ok(val) =
        HeaderValue::from_str(&format!("\"300-in-1min\"; r={remaining}; t={reset_secs}"))
    {
        headers.insert(HeaderName::from_static("ratelimit"), val);
    }
    if let Ok(val) = HeaderValue::from_str("\"300-in-1min\"; q=300; w=60") {
        headers.insert(HeaderName::from_static("ratelimit-policy"), val);
    }
    res
}

async fn handle_api_fallback(
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    method: Method,
    uri: Uri,
    req_headers: HeaderMap,
    body_bytes: Bytes,
) -> Response {
    let started = Instant::now();
    let method_str = method.as_str().to_string();
    let req_path = uri.path().to_string();

    let config = shared_rs::port::get_config().unwrap_or_else(|_| json!({}));
    let decision = evaluate_mock_request(&config, &method_str, &req_path);

    if decision.delay_ms > 0 {
        tokio::time::sleep(Duration::from_millis(decision.delay_ms)).await;
    }

    let status = StatusCode::from_u16(decision.status_code).unwrap_or(StatusCode::OK);
    let body_json = serde_json::to_string(&decision.body).unwrap_or_else(|_| "null".to_string());
    let body_len = body_json.len();

    let elapsed_ms = started.elapsed().as_secs_f64() * 1000.0;
    let response_time_ms = elapsed_ms.round() as u64;

    let path_and_query = uri
        .path_and_query()
        .map_or(req_path.as_str(), |pq| pq.as_str());
    println!(
        "{method_str} {path_and_query} {} {elapsed_ms:.3} ms - {body_len}",
        status.as_u16()
    );

    let parsed_req_body = parse_request_body(&req_headers, &body_bytes);
    let req_headers_json = headers_to_json(&req_headers);
    let query_json = parse_query_to_json(uri.query());
    let client_ip = req_headers
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .map_or_else(|| addr.ip().to_string(), str::to_string);

    let mut resp_headers_map = Map::new();
    resp_headers_map.insert(
        "content-type".to_string(),
        Value::String("application/json; charset=utf-8".to_string()),
    );
    resp_headers_map.insert(
        "content-length".to_string(),
        Value::String(body_len.to_string()),
    );
    resp_headers_map.insert(
        "access-control-allow-origin".to_string(),
        Value::String("*".to_string()),
    );

    let log_entry = json!({
        "method": normalize_method(&method_str),
        "path": req_path,
        "matchedRoute": decision.matched_route,
        "statusCode": status.as_u16(),
        "statusText": status.canonical_reason().unwrap_or_else(|| get_status_text(status.as_u16())),
        "responseTimeMs": response_time_ms,
        "resultType": decision.result_type,
        "matchType": decision.match_type,
        "params": decision.params,
        "query": to_log_value(query_json),
        "requestHeaders": req_headers_json,
        "requestBody": parsed_req_body.map(to_log_value).unwrap_or(Value::Null),
        "responseHeaders": Value::Object(resp_headers_map),
        "responseBody": to_log_value(decision.body),
        "clientIp": client_ip,
    });
    let _ = shared_rs::port::add_request_log(log_entry);

    (
        status,
        [(
            HeaderName::from_static("content-type"),
            HeaderValue::from_static("application/json; charset=utf-8"),
        )],
        body_json,
    )
        .into_response()
}

fn parse_request_body(headers: &HeaderMap, bytes: &Bytes) -> Option<Value> {
    if bytes.is_empty() {
        return None;
    }
    let is_json = headers
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .is_some_and(|ct| ct.to_ascii_lowercase().contains("application/json"));
    if !is_json {
        return None;
    }
    serde_json::from_slice::<Value>(bytes).ok()
}

fn headers_to_json(headers: &HeaderMap) -> Value {
    let mut map = Map::new();
    for (k, v) in headers {
        if let Ok(val) = v.to_str() {
            map.insert(k.as_str().to_string(), Value::String(val.to_string()));
        }
    }
    Value::Object(map)
}

fn parse_query_to_json(query: Option<&str>) -> Value {
    let mut map = Map::new();
    if let Some(q) = query {
        for (k, v) in url::form_urlencoded::parse(q.as_bytes()) {
            map.insert(k.into_owned(), Value::String(v.into_owned()));
        }
    }
    Value::Object(map)
}

fn json_response(status: StatusCode, value: &Value) -> Response {
    let body = serde_json::to_string(value).unwrap_or_else(|_| "null".to_string());
    (
        status,
        [(
            HeaderName::from_static("content-type"),
            HeaderValue::from_static("application/json; charset=utf-8"),
        )],
        body,
    )
        .into_response()
}

async fn serve_index() -> Response {
    (
        [(
            HeaderName::from_static("content-type"),
            HeaderValue::from_static("text/html; charset=utf-8"),
        )],
        INDEX_HTML,
    )
        .into_response()
}

async fn serve_requests_html() -> Response {
    (
        [(
            HeaderName::from_static("content-type"),
            HeaderValue::from_static("text/html; charset=utf-8"),
        )],
        REQUESTS_HTML,
    )
        .into_response()
}

async fn serve_style_css() -> Response {
    (
        [(
            HeaderName::from_static("content-type"),
            HeaderValue::from_static("text/css; charset=utf-8"),
        )],
        STYLE_CSS,
    )
        .into_response()
}

async fn serve_editor_js() -> Response {
    (
        [(
            HeaderName::from_static("content-type"),
            HeaderValue::from_static("application/javascript; charset=utf-8"),
        )],
        EDITOR_JS,
    )
        .into_response()
}

async fn serve_editor2_js() -> Response {
    (
        [(
            HeaderName::from_static("content-type"),
            HeaderValue::from_static("application/javascript; charset=utf-8"),
        )],
        EDITOR2_JS,
    )
        .into_response()
}

async fn serve_requests_js() -> Response {
    (
        [(
            HeaderName::from_static("content-type"),
            HeaderValue::from_static("application/javascript; charset=utf-8"),
        )],
        REQUESTS_JS,
    )
        .into_response()
}

async fn serve_theme_js() -> Response {
    (
        [(
            HeaderName::from_static("content-type"),
            HeaderValue::from_static("application/javascript; charset=utf-8"),
        )],
        THEME_JS,
    )
        .into_response()
}

async fn get_api_port(State(state): State<EditorState>) -> Response {
    json_response(StatusCode::OK, &json!({ "port": state.api_port }))
}

async fn get_config() -> Response {
    let cfg = shared_rs::port::get_config().unwrap_or_else(|_| json!({}));
    json_response(StatusCode::OK, &cfg)
}

async fn post_config(bytes: Bytes) -> Response {
    let Ok(next) = serde_json::from_slice::<Value>(&bytes) else {
        return json_response(StatusCode::BAD_REQUEST, &json!({ "ok": false }));
    };
    shared_rs::port::store::set_config(next);
    json_response(StatusCode::OK, &json!({ "ok": true }))
}

async fn get_logs() -> Response {
    let logs = shared_rs::port::get_request_logs().unwrap_or_else(|_| json!([]));
    json_response(StatusCode::OK, &json!({ "logs": logs }))
}

async fn delete_logs() -> Response {
    shared_rs::port::store::clear_request_logs();
    json_response(StatusCode::OK, &json!({ "ok": true }))
}
