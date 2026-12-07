//! The Rust port of `src/api/`.

#![forbid(unsafe_code)]

pub mod mock_handler;
mod pinned;

use serde_json::{Map, Value, json};

use crate::js;

/// Port of `findMockRoute` (`src/api/handler.js:81`).
pub fn find_mock_route(
    source_config: Value,
    method: Value,
    request_path: Value,
) -> Result<Value, String> {
    let req_method = normalize_method_name(&method);
    let norm_req_path = normalize_route_path(&request_path);

    let entries: Vec<RouteEntry> = get_route_entries(&source_config)
        .into_iter()
        .filter(|e| e.method == req_method)
        .collect();

    if let Some(exact) = entries.iter().find(|e| e.normalized_path == norm_req_path) {
        return Ok(json!({
            "config": exact.config,
            "method": exact.method,
            "path": exact.path,
            "matchType": "exact",
            "params": {},
        }));
    }

    for entry in entries {
        if let Some(params) = match_params_inner(&entry.normalized_path, &norm_req_path) {
            return Ok(json!({
                "config": entry.config,
                "method": entry.method,
                "path": entry.path,
                "matchType": "params",
                "params": params,
            }));
        }
    }

    Ok(Value::Null)
}

/// Port of `matchParameterizedPath` (`src/api/handler.js:122`).
pub fn match_parameterized_path(route_path: Value, request_path: Value) -> Result<Value, String> {
    let route_str = normalize_route_path(&route_path);
    let req_str = normalize_route_path(&request_path);
    match match_params_inner(&route_str, &req_str) {
        Some(params) => Ok(Value::Object(params)),
        None => Ok(Value::Null),
    }
}

/// Port of `chance` (`src/api/random.js:1`).
pub fn chance(percent: Value) -> Result<Value, String> {
    let pct = js_to_number(&percent);
    Ok(Value::Bool(pinned::random() * 100.0 < pct))
}

/// Port of `pickRandom` (`src/api/random.js:5`).
pub fn pick_random(arr: Value) -> Result<Value, String> {
    if matches!(arr, Value::Null) {
        return Err("TypeError: Cannot read properties of null (reading 'length')".to_string());
    }
    if js::is_undefined(&arr) {
        return Err(
            "TypeError: Cannot read properties of undefined (reading 'length')".to_string(),
        );
    }

    match arr {
        Value::Array(items) => {
            if items.is_empty() {
                return Ok(js::undefined());
            }
            let idx = (pinned::random() * (items.len() as f64)).floor() as usize;
            Ok(items.get(idx).cloned().unwrap_or_else(js::undefined))
        }
        Value::String(s) => {
            let units: Vec<u16> = s.encode_utf16().collect();
            if units.is_empty() {
                return Ok(js::undefined());
            }
            let idx = (pinned::random() * (units.len() as f64)).floor() as usize;
            Ok(units
                .get(idx)
                .map_or_else(js::undefined, |u| js::utf16_string(&[*u])))
        }
        _ => {
            // In JS, `{}.length` is `undefined`; `Math.random() * undefined` is `NaN`; `arr[NaN]` is `undefined`.
            let _ = pinned::random();
            Ok(js::undefined())
        }
    }
}

struct RouteEntry {
    method: String,
    path: String,
    normalized_path: String,
    config: Value,
}

fn get_route_entries(source_config: &Value) -> Vec<RouteEntry> {
    let mut entries = Vec::new();
    for (key, value) in js_object_entries(source_config) {
        if let Some((method, path)) = parse_flat_mock_key(&key)
            && is_js_non_null_non_array_object(&value)
        {
            entries.push(create_route_entry(&method, &path, value));
            continue;
        }

        let Value::Array(routes) = value else {
            continue;
        };
        for route in routes {
            let first = js_object_entries(&route).into_iter().next();
            let Some((path, route_config)) = first else {
                continue;
            };
            if path.is_empty() || !is_js_object_or_array(&route_config) {
                continue;
            }
            entries.push(create_route_entry(&key, &path, route_config));
        }
    }
    entries
}

fn create_route_entry(method: &str, path: &str, config: Value) -> RouteEntry {
    let normalized_path = normalize_route_path_str(path);
    RouteEntry {
        method: normalize_method_str(method),
        path: normalized_path.clone(),
        normalized_path,
        config,
    }
}

fn parse_flat_mock_key(key: &str) -> Option<(String, String)> {
    let trimmed = key.trim();
    let method_len = trimmed.bytes().take_while(u8::is_ascii_alphabetic).count();
    if method_len == 0 {
        return None;
    }
    let method = &trimmed[..method_len];
    let rest = &trimmed[method_len..];
    let ws_len: usize = rest
        .chars()
        .take_while(|c| c.is_whitespace())
        .map(char::len_utf8)
        .sum();
    if ws_len == 0 {
        return None;
    }
    let path = &rest[ws_len..];
    if path.is_empty() || path.contains(['\n', '\r', '\u{2028}', '\u{2029}']) {
        return None;
    }
    Some((normalize_method_str(method), path.to_string()))
}

pub(crate) fn normalize_method_name(method: &Value) -> String {
    let raw = js_or_fallback(method, "GET");
    normalize_method_str(&raw)
}

fn normalize_method_str(method: &str) -> String {
    method.trim().to_ascii_uppercase()
}

fn normalize_route_path(path: &Value) -> String {
    let raw = js_or_fallback(path, "/");
    normalize_route_path_str(&raw)
}

fn normalize_route_path_str(path: &str) -> String {
    let raw = path.trim().split('?').next().unwrap_or("");
    let raw = if raw.is_empty() { "/" } else { raw };
    let with_slash = if raw.starts_with('/') {
        raw.to_string()
    } else {
        format!("/{raw}")
    };
    if with_slash == "/" {
        return with_slash;
    }
    let stripped = with_slash.trim_end_matches('/');
    if stripped.is_empty() {
        "/".to_string()
    } else {
        stripped.to_string()
    }
}

fn split_route_path(path: &str) -> Vec<String> {
    normalize_route_path_str(path)
        .split('/')
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect()
}

fn match_params_inner(route_path: &str, request_path: &str) -> Option<Map<String, Value>> {
    let route_segments = split_route_path(route_path);
    let request_segments = split_route_path(request_path);
    if route_segments.len() != request_segments.len() {
        return None;
    }

    let mut params = Map::new();
    let mut has_param = false;

    for (route_seg, req_seg) in route_segments.iter().zip(request_segments.iter()) {
        if let Some(name) = route_seg.strip_prefix(':')
            && !name.is_empty()
        {
            has_param = true;
            params.insert(
                name.to_string(),
                Value::String(decode_path_segment(req_seg)),
            );
            continue;
        }
        if route_seg != req_seg {
            return None;
        }
    }

    if has_param { Some(params) } else { None }
}

fn decode_path_segment(segment: &str) -> String {
    let bytes = segment.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            if i + 2 >= bytes.len() {
                return segment.to_string();
            }
            let (Some(hi), Some(lo)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2])) else {
                return segment.to_string();
            };
            out.push((hi << 4) | lo);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).unwrap_or_else(|_| segment.to_string())
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

fn is_js_falsy(val: &Value) -> bool {
    if js::is_undefined(val) {
        return true;
    }
    if let Some(n) = js::as_number(val) {
        return n == 0.0 || n.is_nan();
    }
    match val {
        Value::Null => true,
        Value::Bool(b) => !b,
        Value::Number(n) => n.as_f64().is_some_and(|x| x == 0.0 || x.is_nan()),
        Value::String(s) => s.is_empty(),
        Value::Array(_) | Value::Object(_) => false,
    }
}

fn js_or_fallback(val: &Value, fallback: &str) -> String {
    if is_js_falsy(val) {
        fallback.to_string()
    } else {
        js_to_string(val)
    }
}

fn js_to_string(val: &Value) -> String {
    if js::is_undefined(val) {
        return "undefined".to_string();
    }
    if let Some(n) = js::as_number(val) {
        return js::number_to_string(n);
    }
    match val {
        Value::Null => "null".to_string(),
        Value::Bool(b) => if *b { "true" } else { "false" }.to_string(),
        Value::Number(n) => n
            .as_f64()
            .map_or_else(|| n.to_string(), js::number_to_string),
        Value::String(s) => s.clone(),
        Value::Array(items) => items
            .iter()
            .map(|item| {
                if matches!(item, Value::Null) || js::is_undefined(item) {
                    String::new()
                } else {
                    js_to_string(item)
                }
            })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(_) => "[object Object]".to_string(),
    }
}

fn js_to_number(val: &Value) -> f64 {
    if js::is_undefined(val) {
        return f64::NAN;
    }
    if let Some(n) = js::as_number(val) {
        return n;
    }
    match val {
        Value::Null | Value::Bool(false) => 0.0,
        Value::Bool(true) => 1.0,
        Value::Number(n) => n.as_f64().unwrap_or(f64::NAN),
        Value::String(s) => {
            let trimmed = s.trim();
            if trimmed.is_empty() {
                0.0
            } else {
                trimmed.parse::<f64>().unwrap_or(f64::NAN)
            }
        }
        Value::Array(items) => match items.as_slice() {
            [] => 0.0,
            [single] => {
                if matches!(single, Value::Null) || js::is_undefined(single) {
                    0.0
                } else {
                    js_to_number(single)
                }
            }
            _ => f64::NAN,
        },
        Value::Object(_) => f64::NAN,
    }
}

fn is_js_non_null_non_array_object(val: &Value) -> bool {
    matches!(val, Value::Object(_)) && !js::is_undefined(val) && js::as_number(val).is_none()
}

fn is_js_object_or_array(val: &Value) -> bool {
    matches!(val, Value::Array(_)) || is_js_non_null_non_array_object(val)
}

fn js_object_entries(val: &Value) -> Vec<(String, Value)> {
    if js::is_undefined(val) || js::as_number(val).is_some() {
        return Vec::new();
    }
    match val {
        Value::Object(map) => map.iter().map(|(k, v)| (k.clone(), v.clone())).collect(),
        Value::Array(items) => items
            .iter()
            .enumerate()
            .map(|(i, v)| (i.to_string(), v.clone()))
            .collect(),
        Value::String(s) => s
            .chars()
            .enumerate()
            .map(|(i, c)| (i.to_string(), Value::String(c.to_string())))
            .collect(),
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_find_mock_route_exact_beats_params() {
        let cfg = json!({
            "GET /users/:id": { "id": "param" },
            "GET /users/me": { "id": "exact" }
        });
        let matched = find_mock_route(cfg, json!("get"), json!("/users/me")).unwrap();
        assert_eq!(matched["matchType"], "exact");
        assert_eq!(matched["config"]["id"], "exact");
    }

    #[test]
    fn test_parameterized_and_bad_percent() {
        let ok = match_parameterized_path(json!("/u/:id"), json!("/u/hello%20world")).unwrap();
        assert_eq!(ok["id"], "hello world");
        let bad = match_parameterized_path(json!("/u/:id"), json!("/u/%E0%A4%A")).unwrap();
        assert_eq!(bad["id"], "%E0%A4%A");
    }

    #[test]
    fn test_evaluate_mock_request() {
        let cfg = json!({
            "GET /users/:id": {
                "behavior": { "successRate": 100 },
                "responses": {
                    "success": { "statusCode": 200, "body": { "user": "{{ params.id }}" } }
                }
            }
        });
        let d = mock_handler::evaluate_mock_request(&cfg, "GET", "/users/42");
        assert_eq!(d.status_code, 200);
        assert_eq!(d.body["user"], "42");
    }
}
