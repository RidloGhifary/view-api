//! Glue from the front door to `api-rs`, `shared-rs`, and the `axum` servers for `dev`.

use std::ffi::OsString;
use std::process::ExitCode;

use clap::ArgMatches;

use crate::servers;
use crate::units::shared::DEV_HELP;

pub fn run(_command: &str, matches: &ArgMatches) -> ExitCode {
    let raw_args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|s| s.to_string_lossy().into_owned())
        .collect();
    let args: Vec<String> = if let Some(pos) = raw_args.iter().position(|a| a == "dev") {
        raw_args[pos + 1..].to_vec()
    } else {
        matches
            .get_many::<OsString>("args")
            .into_iter()
            .flatten()
            .map(|s| s.to_string_lossy().into_owned())
            .collect()
    };

    let parsed = match parse_dev_args(&args) {
        Ok(Some(p)) => p,
        Ok(None) => {
            println!("{DEV_HELP}");
            return ExitCode::SUCCESS;
        }
        Err(msg) => {
            eprintln!("{msg}");
            return ExitCode::from(1);
        }
    };

    if let Some(ref config_path) = parsed.config_path
        && !config_path.is_empty()
        && !config_path.ends_with(".json")
    {
        eprintln!("➜ Config file must be a .json file");
        return ExitCode::from(1);
    }

    if let (Some(api_raw), Some(ui_raw)) = (&parsed.api_port_explicit, &parsed.ui_port_explicit)
        && api_raw == ui_raw
    {
        eprintln!("➜ API port and UI port must be different");
        return ExitCode::from(1);
    }

    let api_port_str = parsed.api_port_explicit.as_deref().unwrap_or("8723");
    let ui_port_str = parsed.ui_port_explicit.as_deref().unwrap_or("8724");

    if let Err(msg) = shared_rs::port::store::load_config(parsed.config_path.as_deref()) {
        eprintln!("Error: {msg}");
        return ExitCode::from(1);
    }

    let api_port = match parse_port(api_port_str) {
        Ok(p) => p,
        Err(msg) => {
            eprintln!("{msg}");
            return ExitCode::from(1);
        }
    };
    let ui_port = match parse_port(ui_port_str) {
        Ok(p) => p,
        Err(msg) => {
            eprintln!("{msg}");
            return ExitCode::from(1);
        }
    };

    if let Err(msg) = servers::run_servers(api_port, ui_port) {
        eprintln!("{msg}");
        return ExitCode::from(1);
    }

    ExitCode::SUCCESS
}

struct DevArgs {
    config_path: Option<String>,
    api_port_explicit: Option<String>,
    ui_port_explicit: Option<String>,
}

fn parse_dev_args(args: &[String]) -> Result<Option<DevArgs>, String> {
    let mut config_path: Option<String> = None;
    let mut api_port_explicit: Option<String> = None;
    let mut ui_port_explicit: Option<String> = None;
    let mut positional_count = 0usize;
    let mut after_double_dash = false;
    let mut idx = 0usize;

    while idx < args.len() {
        let arg = &args[idx];
        if !after_double_dash && arg == "--" {
            after_double_dash = true;
            idx += 1;
            continue;
        }
        if !after_double_dash && (arg == "-h" || arg == "--help") {
            return Ok(None);
        }
        if !after_double_dash && arg == "--api-port" {
            let val = args
                .get(idx + 1)
                .ok_or_else(|| "error: option '--api-port <port>' argument missing".to_string())?;
            api_port_explicit = Some(val.clone());
            idx += 2;
            continue;
        }
        if !after_double_dash && let Some(val) = arg.strip_prefix("--api-port=") {
            api_port_explicit = Some(val.to_string());
            idx += 1;
            continue;
        }
        if !after_double_dash && arg == "--ui-port" {
            let val = args
                .get(idx + 1)
                .ok_or_else(|| "error: option '--ui-port <port>' argument missing".to_string())?;
            ui_port_explicit = Some(val.clone());
            idx += 2;
            continue;
        }
        if !after_double_dash && let Some(val) = arg.strip_prefix("--ui-port=") {
            ui_port_explicit = Some(val.to_string());
            idx += 1;
            continue;
        }
        if !after_double_dash && arg.starts_with('-') {
            return Err(format!("error: unknown option '{arg}'"));
        }
        positional_count += 1;
        if positional_count > 1 {
            return Err(format!(
                "error: too many arguments for 'dev'. Expected 1 argument but got {positional_count}."
            ));
        }
        config_path = Some(arg.clone());
        idx += 1;
    }

    Ok(Some(DevArgs {
        config_path,
        api_port_explicit,
        ui_port_explicit,
    }))
}

fn parse_port(raw: &str) -> Result<u16, String> {
    let trimmed = raw.trim();
    let num: i64 = trimmed.parse().map_err(|_| {
        format!(
            "RangeError [ERR_SOCKET_BAD_PORT]: options.port should be >= 0 and < 65536. Received {raw}."
        )
    })?;
    if !(0..65536).contains(&num) {
        return Err(format!(
            "RangeError [ERR_SOCKET_BAD_PORT]: options.port should be >= 0 and < 65536. Received type number ({num})."
        ));
    }
    Ok(num as u16)
}
