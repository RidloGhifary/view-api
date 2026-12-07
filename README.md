# view-api

A lightweight local mock API server and live visual editor driven by a single JSON configuration file.

`view-api` now runs on a **Rust** runtime (`axum` + `clap` in `rust/app/`) for fast startup, low memory footprint, and native execution, while keeping the exact same local-first workflow, JSON config shape, and Node.js CLI compatibility.

## Features

- **Rust runtime** (`rust/app` `mock-runner` binary) with `rust-anything` front-door fallback to Node.js
- **Live visual editor** (CodeMirror 6) with auto-save, `Prettify`, and Light / Dark themes
- **Dedicated Request Log** (`/requests`) to inspect headers, bodies, latency, and replay requests
- **Route parameters** (`:id`) with `{{ params.id }}` placeholder interpolation
- **Response simulation** with configurable `successRate`, `errors`, and `delay`
- **Customizable ports** (`--api-port` and `--ui-port`)
- **Works fully offline** with zero backend setup

## Usage

### Run with `npx` / Node.js

```bash
# Start with built-in default endpoints
npx view-api dev

# Or load your own JSON config file
npx view-api dev src/mocks/mock.json
```

Or install the Node CLI globally:

```bash
npm install -g view-api
view-api dev
```

### Run with Rust / Cargo

Build and run the native Rust binary directly from source:

```bash
# Build the Rust binary
cargo build --release --manifest-path rust/app/Cargo.toml

# Run with the built-in default config
cargo run --manifest-path rust/app/Cargo.toml -- dev

# Or run with a custom config and ports
cargo run --manifest-path rust/app/Cargo.toml -- dev src/mocks/mock.json --api-port 4000 --ui-port 4001
```

### Front-Door Fallback Mode

The Rust binary (`rust/app`) owns the CLI entry point (`mock-runner`) and uses the `shared-rs` and `api-rs` crates. The original Node.js implementation (`bin/mock-runner.js`) remains available as a runtime fallback via environment variables:

```bash
RUST_ANYTHING_MODE=old ./rust/app/target/debug/mock-runner dev src/mocks/mock.json
# Or per-unit kill switches:
RUST_ANYTHING_UNIT_SHARED=original ./rust/app/target/debug/mock-runner --help
RUST_ANYTHING_UNIT_API=original ./rust/app/target/debug/mock-runner dev src/mocks/mock.json
```

### CLI Options

```bash
view-api dev [configPath] [options]
```

| Option              | Description              | Default |
| ------------------- | ------------------------ | ------- |
| `--api-port <port>` | Port to run the mock API | `8723`  |
| `--ui-port <port>`  | Port to run the editor   | `8724`  |

Example:

```bash
view-api dev src/mocks/mock.json --api-port 4000 --ui-port 4001
```

Output:

```text
➜ API running at   http://localhost:4000
➜ EDITOR running at   http://localhost:4001
```

### Behavior Options

| Option        | Description                                            |
| ------------- | ------------------------------------------------------ |
| `successRate` | Percentage (`0`–`100`) determining success vs error    |
| `delay`       | Response delay in milliseconds for successful requests |

## Project Structure

```text
bin/
  mock-runner.js        # Original Node.js CLI entry point
src/
  api/                  # Node.js mock route matching & Express server
  editor/               # Node.js editor server & vanilla HTML/CSS/JS + CodeMirror 6 UI
  shared/               # Node.js config & request log store
  mocks/mock.json       # Sample mock configuration
rust/
  app/                  # Rust front-door binary (`mock-runner`) with clap & axum servers
  api-rs/               # Ported route matching, param interpolation, & random helpers
  shared-rs/            # Ported config & request log state crate
  app-cases/            # Recorded CLI behavior cases
docs/
  index.html            # Static landing page
```

## Local Development & Verification

```bash
# Node.js dev server (nodemon)
npm run dev

# Build and run Rust/Node CLI + HTTP parity tests
cargo build --manifest-path rust/app/Cargo.toml
cargo test --manifest-path rust/app/Cargo.toml

# Verify individual ported Rust crates
rust-anything gate rust/shared-rs
rust-anything gate rust/api-rs
```

## License

Licensed under the MIT License.
