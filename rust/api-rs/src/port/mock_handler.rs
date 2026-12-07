//! Additional request-handling helpers for `rust/app`'s axum API server.

use serde_json::{Map, Value, json};

use crate::port::{chance, find_mock_route, normalize_method_name, pick_random};

const LOG_VALUE_MAX_LENGTH: usize = 12_000;

/// Evaluated mock response ready to be sent by `axum` and logged to `shared_rs`.
pub struct MockDecision {
    pub status_code: u16,
    pub body: Value,
    pub delay_ms: u64,
    pub result_type: &'static str,
    pub matched_route: Option<String>,
    pub match_type: String,
    pub params: Value,
}

/// Evaluates `handleMockRequest` logic against a loaded mock config.
pub fn evaluate_mock_request(config: &Value, method: &str, request_path: &str) -> MockDecision {
    let matched = find_mock_route(
        config.clone(),
        Value::String(method.to_string()),
        Value::String(request_path.to_string()),
    )
    .unwrap_or(Value::Null);

    let Some(match_obj) = matched.as_object() else {
        return MockDecision {
            status_code: 404,
            body: json!({
                "status": "failed",
                "message": "Mock not found",
            }),
            delay_ms: 0,
            result_type: "not_found",
            matched_route: None,
            match_type: "none".to_string(),
            params: json!({}),
        };
    };

    let route_config = match_obj.get("config").cloned().unwrap_or(Value::Null);
    let matched_route = match_obj
        .get("path")
        .and_then(Value::as_str)
        .map(str::to_string);
    let match_type = match_obj
        .get("matchType")
        .and_then(Value::as_str)
        .unwrap_or("none")
        .to_string();
    let params = match_obj
        .get("params")
        .cloned()
        .unwrap_or_else(|| json!({}));

    let behavior = route_config.get("behavior").unwrap_or(&Value::Null);
    let success_rate = behavior
        .get("successRate")
        .cloned()
        .unwrap_or_else(|| json!(100));
    let is_success = chance(success_rate)
        .ok()
        .and_then(|v| v.as_bool())
        .unwrap_or(true);

    let responses = route_config.get("responses").unwrap_or(&Value::Null);
    let errors = responses
        .get("errors")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();

    if is_success || errors.is_empty() {
        let success_obj = responses.get("success").unwrap_or(&Value::Null);
        let status_code = parse_status_code(success_obj.get("statusCode"), 200);
        let delay_ms = behavior
            .get("delay")
            .and_then(Value::as_f64)
            .filter(|d| d.is_finite() && *d > 0.0)
            .map_or(0, |d| d as u64);

        let body = success_obj.get("body").cloned().unwrap_or(Value::Null);
        if is_js_falsy_body(&body) {
            return MockDecision {
                status_code,
                body: Value::String("No response body defined".to_string()),
                delay_ms: 0,
                result_type: "success",
                matched_route,
                match_type,
                params,
            };
        }

        return MockDecision {
            status_code,
            body: apply_param_placeholders(body, &params),
            delay_ms,
            result_type: "success",
            matched_route,
            match_type,
            params,
        };
    }

    let picked = pick_random(Value::Array(errors)).unwrap_or(Value::Null);
    let status_code = parse_status_code(picked.get("statusCode"), 500);
    let err_body = picked.get("body").cloned().unwrap_or(Value::Null);
    if is_js_falsy_body(&err_body) {
        return MockDecision {
            status_code,
            body: Value::String("No error body defined".to_string()),
            delay_ms: 0,
            result_type: "error",
            matched_route,
            match_type,
            params,
        };
    }

    MockDecision {
        status_code,
        body: apply_param_placeholders(err_body, &params),
        delay_ms: 0,
        result_type: "error",
        matched_route,
        match_type,
        params,
    }
}

fn parse_status_code(val: Option<&Value>, default: u16) -> u16 {
    val.and_then(Value::as_u64)
        .and_then(|n| u16::try_from(n).ok())
        .filter(|n| (100..=599).contains(n))
        .unwrap_or(default)
}

fn is_js_falsy_body(val: &Value) -> bool {
    match val {
        Value::Null => true,
        Value::Bool(b) => !b,
        Value::Number(n) => n.as_f64().is_some_and(|x| x == 0.0 || x.is_nan()),
        Value::String(s) => s.is_empty(),
        _ => false,
    }
}

/// Replaces `{{ params.<name> }}` placeholders inside string values recursively.
pub fn apply_param_placeholders(body: Value, params: &Value) -> Value {
    let Some(param_map) = params.as_object() else {
        return body;
    };
    if param_map.is_empty() {
        return body;
    }
    replace_param_placeholders(body, param_map)
}

fn replace_param_placeholders(value: Value, params: &Map<String, Value>) -> Value {
    match value {
        Value::String(s) => Value::String(replace_in_string(&s, params)),
        Value::Array(items) => Value::Array(
            items
                .into_iter()
                .map(|item| replace_param_placeholders(item, params))
                .collect(),
        ),
        Value::Object(map) => Value::Object(
            map.into_iter()
                .map(|(k, v)| (k, replace_param_placeholders(v, params)))
                .collect(),
        ),
        other => other,
    }
}

fn replace_in_string(input: &str, params: &Map<String, Value>) -> String {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(start) = rest.find("{{") {
        out.push_str(&rest[..start]);
        let after_open = &rest[start + 2..];
        if let Some(end) = after_open.find("}}") {
            let inner = after_open[..end].trim();
            if let Some(name) = inner.strip_prefix("params.")
                && !name.is_empty()
                && name
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
                && let Some(val) = params.get(name)
            {
                if let Some(s) = val.as_str() {
                    out.push_str(s);
                } else {
                    out.push_str(&val.to_string());
                }
                rest = &after_open[end + 2..];
                continue;
            }
        }
        out.push_str("{{");
        rest = after_open;
    }
    out.push_str(rest);
    out
}

/// Matches `getStatusText` in `src/api/handler.js:183`.
pub fn get_status_text(status_code: u16) -> &'static str {
    match status_code {
        200 => "OK",
        201 => "Created",
        204 => "No Content",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        500 => "Internal Server Error",
        _ => "Unknown",
    }
}

/// Normalizes an HTTP method string to uppercase, matching `normalizeMethodName`.
pub fn normalize_method(method: &str) -> String {
    normalize_method_name(&Value::String(method.to_string()))
}

/// Matches `toLogValue` in `src/api/handler.js:301`.
pub fn to_log_value(value: Value) -> Value {
    let serialized = value.to_string();
    if serialized.chars().count() <= LOG_VALUE_MAX_LENGTH {
        return value;
    }
    let preview: String = serialized.chars().take(LOG_VALUE_MAX_LENGTH).collect();
    json!({
        "truncated": true,
        "preview": preview,
        "size": serialized.chars().count(),
    })
}
