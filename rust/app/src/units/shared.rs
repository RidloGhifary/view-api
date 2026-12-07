//! Glue for root (`mock-runner`) and `help` commands in `rust/app`.

use std::ffi::OsString;
use std::process::ExitCode;

use clap::ArgMatches;

pub const ROOT_HELP: &str = "\
Usage: view-api [options] [command]

Run mock APIs locally from a JSON configuration file

Options:
  -V, --version               output the version number
  -h, --help                  display help for command

Commands:
  dev [options] [configPath]  Start mock API with live editor UI
  help [command]              display help for command";

pub const DEV_HELP: &str = "\
Usage: view-api dev [options] [configPath]

Start mock API with live editor UI

Options:
  --api-port <port>  API port (default: 8723)
  --ui-port <port>   Editor UI port (default: 8724)
  -h, --help         display help for command";

pub fn run(command: &str, matches: &ArgMatches) -> ExitCode {
    let raw_args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|s| s.to_string_lossy().into_owned())
        .collect();

    if command == "help" {
        return run_help(matches, &raw_args);
    }

    run_root(&raw_args)
}

fn run_root(args: &[String]) -> ExitCode {
    if args.is_empty() {
        eprintln!("{ROOT_HELP}");
        return ExitCode::from(1);
    }

    for arg in args {
        if arg == "-V" || arg == "--version" {
            println!("2.0.0");
            return ExitCode::SUCCESS;
        }
        if arg == "-h" || arg == "--help" {
            println!("{ROOT_HELP}");
            return ExitCode::SUCCESS;
        }
        if arg.starts_with('-') && arg != "--" {
            if arg.starts_with('-')
                && !arg.starts_with("--")
                && arg.len() > 2
                && let Some(ch) = arg.chars().nth(1)
            {
                match ch {
                    'V' => {
                        println!("2.0.0");
                        return ExitCode::SUCCESS;
                    }
                    'h' => {
                        println!("{ROOT_HELP}");
                        return ExitCode::SUCCESS;
                    }
                    other => {
                        eprintln!("error: unknown option '-{other}'");
                        return ExitCode::from(1);
                    }
                }
            }
            eprintln!("error: unknown option '{arg}'");
            return ExitCode::from(1);
        }
        if arg != "--" {
            eprintln!("error: unknown command '{arg}'");
            return ExitCode::from(1);
        }
    }

    eprintln!("{ROOT_HELP}");
    ExitCode::from(1)
}

fn run_help(matches: &ArgMatches, raw_args: &[String]) -> ExitCode {
    if raw_args.iter().any(|a| a == "-h" || a == "--help") {
        println!("{ROOT_HELP}");
        return ExitCode::SUCCESS;
    }

    let rest: Vec<String> = matches
        .get_many::<OsString>("args")
        .into_iter()
        .flatten()
        .map(|s| s.to_string_lossy().into_owned())
        .collect();

    match rest.first().map(String::as_str) {
        None | Some("") => {
            println!("{ROOT_HELP}");
            ExitCode::SUCCESS
        }
        Some("dev") => {
            println!("{DEV_HELP}");
            ExitCode::SUCCESS
        }
        Some(_) => {
            eprintln!("{ROOT_HELP}");
            ExitCode::from(1)
        }
    }
}
