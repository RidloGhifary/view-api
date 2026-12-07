//! Additional shared state helpers used by the standalone Rust app (`rust/app`).

use std::fs;
use std::path::Path;

use serde_json::{Value, json};

use crate::port::{CONFIG, LOGS};

/// Returns the built-in default mock configuration from `src/shared/defaultConfig.js`.
pub fn default_mock_config() -> Value {
    json!({
        "GET /health": {
            "behavior": {
                "successRate": 100,
                "delay": 3000
            },
            "responses": {
                "success": {
                    "statusCode": 200,
                    "body": {
                        "status": "success",
                        "message": "Life is good!",
                        "data": { "healthy": true }
                    }
                },
                "errors": [
                    {
                        "statusCode": 500,
                        "body": {
                            "status": "error",
                            "message": "Internal server error"
                        }
                    }
                ]
            }
        },
        "GET /products": {
            "behavior": {
                "successRate": 50
            },
            "responses": {
                "success": {
                    "statusCode": 200,
                    "body": {
                        "status": "success",
                        "data": [
                            { "id": 1, "name": "Product A", "price": 120000 },
                            { "id": 2, "name": "Product B", "price": 90000 }
                        ]
                    }
                },
                "errors": [
                    {
                        "statusCode": 500,
                        "body": {
                            "status": "error",
                            "message": "Internal server error"
                        }
                    }
                ]
            }
        }
    })
}

/// Loads mock configuration from `path`, or loads `default_mock_config()` when empty/None.
pub fn load_config(path: Option<&str>) -> Result<(), String> {
    let next = match path {
        None | Some("") => default_mock_config(),
        Some(p) => {
            if !Path::new(p).exists() {
                return Err(format!("Mock config file not found: {p}"));
            }
            let content = fs::read_to_string(p).map_err(|e| e.to_string())?;
            serde_json::from_str(&content).map_err(|e| e.to_string())?
        }
    };
    set_config(next);
    Ok(())
}

/// Replaces the in-memory mock configuration.
pub fn set_config(next: Value) {
    let mut guard = CONFIG.lock().unwrap_or_else(|e| e.into_inner());
    *guard = next;
}

/// Clears all recorded request logs while keeping `nextLogId` intact.
pub fn clear_request_logs() {
    let mut guard = LOGS.lock().unwrap_or_else(|e| e.into_inner());
    guard.logs.clear();
}
