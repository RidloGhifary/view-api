# Port map: view-api

2 of 5 units have a Rust port; no original changed since it was recorded.

## Ports

| Unit | Crate | In Rust | Kept in the original | Cases | Last diff | Original | Last change |
| --- | --- | --- | --- | ---: | ---: | --- | --- |
| `src/api/` | `rust/api-rs` | `findMockRoute`, `matchParameterizedPath`, `chance`, `pickRandom` | `handleMockRequest`, `startApiServer` | 352 | 352/352 | unchanged | 2026-12-07: wired to dev |
| `src/shared/` | `rust/shared-rs` | `getConfig`, `addRequestLog`, `getRequestLogs` | `loadConfig`, `setConfig`, `clearRequestLogs` | 14 | 14/14 | unchanged | 2026-12-07: wired to mock-runner, help |

## Whole app

| Glue | Runs |
| --- | --- |
| `rust/app/src/units/api.rs` | Rust only |
| `rust/app/src/units/shared.rs` | Rust only |

## Not ported yet

In the order `analyze` suggests.

| Unit | Status | Lines | Exports | Readiness |
| --- | --- | ---: | ---: | ---: |
| `src/editor/` | ready | 43 | 1 | 93 |
| `bin/` | ready | 31 | 0 | 99 |
| `src/editor/public/` | caution | 1342 | 0 | 11 |

Regenerate with `rust-anything map --write`. Commit this file: when the original changes upstream, the next map marks every port whose recording it outdated.
