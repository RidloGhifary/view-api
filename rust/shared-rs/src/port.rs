//! The Rust port of `src/shared/`.

#![forbid(unsafe_code)]

mod pinned;
pub mod store;

use std::sync::{LazyLock, Mutex};

use serde_json::{Map, Value};

const MAX_LOGS: usize = 100;

pub(crate) struct LogStore {
    pub(crate) logs: Vec<Value>,
    pub(crate) next_log_id: u64,
}

pub(crate) static CONFIG: LazyLock<Mutex<Value>> =
    LazyLock::new(|| Mutex::new(Value::Object(Map::new())));

pub(crate) static LOGS: LazyLock<Mutex<LogStore>> = LazyLock::new(|| {
    Mutex::new(LogStore {
        logs: Vec::new(),
        next_log_id: 1,
    })
});

/// Port of `getConfig` (`src/shared/config.js:19`).
pub fn get_config() -> Result<Value, String> {
    let guard = CONFIG.lock().unwrap_or_else(|e| e.into_inner());
    Ok(guard.clone())
}

/// Port of `addRequestLog` (`src/shared/requestLogs.js:6`).
pub fn add_request_log(entry: Value) -> Result<Value, String> {
    let mut guard = LOGS.lock().unwrap_or_else(|e| e.into_inner());
    let id = format!("req_{}", guard.next_log_id);
    guard.next_log_id += 1;
    let timestamp = format_iso_utc(pinned::now_ms());

    let mut raw = Map::new();
    raw.insert("id".to_string(), Value::String(id));
    raw.insert("timestamp".to_string(), Value::String(timestamp));

    match entry {
        Value::Object(obj) => {
            if obj.len() == 1 && obj.get("$undefined").and_then(Value::as_bool) == Some(true) {
                // JS `{ ...undefined }` is a no-op.
            } else {
                for (k, v) in obj {
                    raw.insert(k, v);
                }
            }
        }
        Value::Array(items) => {
            for (idx, item) in items.into_iter().enumerate() {
                raw.insert(idx.to_string(), item);
            }
        }
        Value::String(s) => {
            for (idx, ch) in s.chars().enumerate() {
                raw.insert(idx.to_string(), Value::String(ch.to_string()));
            }
        }
        Value::Null | Value::Bool(_) | Value::Number(_) => {}
    }

    let log = Value::Object(reorder_js_object_keys(raw));
    guard.logs.insert(0, log.clone());
    if guard.logs.len() > MAX_LOGS {
        guard.logs.truncate(MAX_LOGS);
    }
    Ok(log)
}

/// Port of `getRequestLogs` (`src/shared/requestLogs.js:22`).
pub fn get_request_logs() -> Result<Value, String> {
    let guard = LOGS.lock().unwrap_or_else(|e| e.into_inner());
    Ok(Value::Array(guard.logs.clone()))
}

fn parse_js_array_index(key: &str) -> Option<u32> {
    if key == "0" {
        return Some(0);
    }
    if key.is_empty() || key.starts_with('0') || !key.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let val: u64 = key.parse().ok()?;
    if val < u64::from(u32::MAX) {
        Some(val as u32)
    } else {
        None
    }
}

fn reorder_js_object_keys(map: Map<String, Value>) -> Map<String, Value> {
    let mut index_keys: Vec<(u32, String, Value)> = Vec::new();
    let mut string_keys: Vec<(String, Value)> = Vec::new();

    for (k, v) in map {
        if let Some(idx) = parse_js_array_index(&k) {
            index_keys.push((idx, k, v));
        } else {
            string_keys.push((k, v));
        }
    }

    index_keys.sort_by_key(|(idx, _, _)| *idx);

    let mut out = Map::with_capacity(index_keys.len() + string_keys.len());
    for (_, k, v) in index_keys {
        out.insert(k, v);
    }
    for (k, v) in string_keys {
        out.insert(k, v);
    }
    out
}

/// Formats epoch milliseconds as JS `Date.prototype.toISOString()` (`YYYY-MM-DDTHH:MM:SS.sssZ`).
fn format_iso_utc(ms_f64: f64) -> String {
    let total_ms = ms_f64.trunc() as i64;
    let days = total_ms.div_euclid(86_400_000);
    let rem_ms = total_ms.rem_euclid(86_400_000);

    let hour = rem_ms / 3_600_000;
    let rem_ms = rem_ms % 3_600_000;
    let minute = rem_ms / 60_000;
    let rem_ms = rem_ms % 60_000;
    let second = rem_ms / 1_000;
    let millis = rem_ms % 1_000;

    let (year, month, day) = civil_from_days(days);
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}.{millis:03}Z")
}

/// Howard Hinnant's civil-from-days algorithm (days since 1970-01-01).
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = y + i64::from(m <= 2);
    (year, m as u32, d as u32)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_iso_utc_formatting() {
        assert_eq!(format_iso_utc(0.0), "1970-01-01T00:00:00.000Z");
        assert_eq!(
            format_iso_utc(1_700_000_000_000.0),
            "2023-11-14T22:13:20.000Z"
        );
    }

    #[test]
    fn test_js_key_ordering() {
        let mut m = Map::new();
        m.insert("id".into(), json!("req_1"));
        m.insert("10".into(), json!(3));
        m.insert("2".into(), json!(4));
        m.insert("zebra".into(), json!(1));
        let ordered = reorder_js_object_keys(m);
        let keys: Vec<&String> = ordered.keys().collect();
        assert_eq!(keys, vec!["2", "10", "id", "zebra"]);
    }

    #[test]
    fn test_config_and_logs_store() {
        store::clear_request_logs();
        store::set_config(json!({"GET /ping": {}}));
        assert_eq!(get_config().unwrap(), json!({"GET /ping": {}}));
        let log = add_request_log(json!({"method": "GET"})).unwrap();
        assert!(log.get("id").is_some());
        assert_eq!(get_request_logs().unwrap().as_array().unwrap().len(), 1);
        store::clear_request_logs();
        assert_eq!(get_request_logs().unwrap().as_array().unwrap().len(), 0);
    }
}
