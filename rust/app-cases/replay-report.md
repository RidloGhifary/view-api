# App replay

Build: `/Users/rdlghifary/Documents/projects/view-api/rust/app/target/debug/mock-runner`

Passed: 44/76

Fallback rate: 0.0% (0/76 cases answered by the original)

## Distinct differences

| Cases | Id | Where | Kind |
| ---: | --- | --- | --- |
| 17 | `a5209fc3` | `stderr` | text |
| 14 | `99123aed` | `stderr` | lines missing |
| 1 | `faf9a293` | `status` | 0→timeout |

## Failing cases

### dev-bad-json

Arguments: `dev bad.json`

at stderr, line 1, column 1, char 0: expected "⟨<⟩anonymous_script…", got "⟨E⟩rror: key must b…"

stderr:

```diff
- <anonymous_script>:1
- {not valid json
-  ^
- 
- SyntaxError: Expected property name or '}' in JSON at position 1 (line 1 column 2)
-     at JSON.parse (<anonymous>)
-     at loadConfig (file:///Users/rdlghifary/Documents/projects/view-api/src/shared/config.js:16:17)
-     at Command.<anonymous> (file:///Users/rdlghifary/Documents/projects/view-api/bin/mock-runner.js:32:5)
-     at Command.listener [as _actionHandler] (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:568:17)
-     at /Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1604:14
-     at Command._chainOrCall (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1488:12)
-     at Command._parseCommand (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1603:27)
-     at /Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1367:27
-     at Command._chainOrCall (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1488:12)
-     at Command._dispatchSubcommand (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1363:25)
- 
- Node.js v24.12.0
+ Error: key must be a string at line 1 column 2
```

### dev-missing-file

Arguments: `dev nonexistent.json`

at stderr (lines missing), line 1, length 1668 expected, 52 got

stderr:

```diff
- file:///Users/rdlghifary/Documents/projects/view-api/src/shared/config.js:13
-     throw new Error(`Mock config file not found: ${path}`);
-           ^
- 
  Error: Mock config file not found: nonexistent.json
-     at loadConfig (file:///Users/rdlghifary/Documents/projects/view-api/src/shared/config.js:13:11)
-     at Command.<anonymous> (file:///Users/rdlghifary/Documents/projects/view-api/bin/mock-runner.js:32:5)
-     at Command.listener [as _actionHandler] (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:568:17)
-     at /Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1604:14
-     at Command._chainOrCall (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1488:12)
-     at Command._parseCommand (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1603:27)
-     at /Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1367:27
-     at Command._chainOrCall (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1488:12)
-     at Command._dispatchSubcommand (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1363:25)
-     at Command._parseCommand (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1559:19)
- 
- Node.js v24.12.0
```

### example-003-dev

Arguments: `dev mock.json`

at stderr (lines missing), line 1, length 1661 expected, 45 got

stderr:

```diff
- file:///Users/rdlghifary/Documents/projects/view-api/src/shared/config.js:13
-     throw new Error(`Mock config file not found: ${path}`);
-           ^
- 
  Error: Mock config file not found: mock.json
-     at loadConfig (file:///Users/rdlghifary/Documents/projects/view-api/src/shared/config.js:13:11)
-     at Command.<anonymous> (file:///Users/rdlghifary/Documents/projects/view-api/bin/mock-runner.js:32:5)
-     at Command.listener [as _actionHandler] (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:568:17)
-     at /Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1604:14
-     at Command._chainOrCall (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1488:12)
-     at Command._parseCommand (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1603:27)
-     at /Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1367:27
-     at Command._chainOrCall (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1488:12)
-     at Command._dispatchSubcommand (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1363:25)
-     at Command._parseCommand (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1559:19)
- 
- Node.js v24.12.0
```

### trap-006-dev

Arguments: `dev --api-port -7 --ui-port 9000`

at stderr (lines missing), line 1, length 1532 expected, 102 got

stderr:

```diff
- node:net:2091
-     validatePort(options.port, 'options.port');
-     ^
- 
  RangeError [ERR_SOCKET_BAD_PORT]: options.port should be >= 0 and < 65536. Received type number (-7).
-     at Server.listen (node:net:2091:5)
-     at app.listen (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/express@5.2.1/node_modules/express/lib/application.js:605:24)
-     at startApiServer (file:///Users/rdlghifary/Documents/projects/view-api/src/api/server.js:17:7)
-     at Command.<anonymous> (file:///Users/rdlghifary/Documents/projects/view-api/bin/mock-runner.js:34:5)
-     at Command.listener [as _actionHandler] (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:568:17)
-     at /Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1604:14
-     at Command._chainOrCall (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1488:12)
-     at Command._parseCommand (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1603:27)
-     at /Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1367:27
-     at Command._chainOrCall (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1488:12) {
-   code: 'ERR_SOCKET_BAD_PORT'
- }
- 
- Node.js v24.12.0
```

### trap-009-dev

Arguments: `dev ''`

at status (0→timeout)

status:

```diff
expected exit code 0, got timed out
```

### trap-011-dev

Arguments: `dev src/mocks/mock.json --api-port -7 --ui-port 4001`

at stderr (lines missing), line 1, length 1532 expected, 102 got

stderr:

```diff
- node:net:2091
-     validatePort(options.port, 'options.port');
-     ^
- 
  RangeError [ERR_SOCKET_BAD_PORT]: options.port should be >= 0 and < 65536. Received type number (-7).
-     at Server.listen (node:net:2091:5)
-     at app.listen (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/express@5.2.1/node_modules/express/lib/application.js:605:24)
-     at startApiServer (file:///Users/rdlghifary/Documents/projects/view-api/src/api/server.js:17:7)
-     at Command.<anonymous> (file:///Users/rdlghifary/Documents/projects/view-api/bin/mock-runner.js:34:5)
-     at Command.listener [as _actionHandler] (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:568:17)
-     at /Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1604:14
-     at Command._chainOrCall (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1488:12)
-     at Command._parseCommand (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1603:27)
-     at /Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1367:27
-     at Command._chainOrCall (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1488:12) {
-   code: 'ERR_SOCKET_BAD_PORT'
- }
- 
- Node.js v24.12.0
```

### trap-014-dev

Arguments: `dev --api-port 9000 --ui-port -7`

at stderr (lines missing), line 1, length 1538 expected, 102 got

stderr:

```diff
- node:net:2091
-     validatePort(options.port, 'options.port');
-     ^
- 
  RangeError [ERR_SOCKET_BAD_PORT]: options.port should be >= 0 and < 65536. Received type number (-7).
-     at Server.listen (node:net:2091:5)
-     at app.listen (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/express@5.2.1/node_modules/express/lib/application.js:605:24)
-     at startEditorServer (file:///Users/rdlghifary/Documents/projects/view-api/src/editor/server.js:54:7)
-     at Command.<anonymous> (file:///Users/rdlghifary/Documents/projects/view-api/bin/mock-runner.js:35:5)
-     at Command.listener [as _actionHandler] (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:568:17)
-     at /Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1604:14
-     at Command._chainOrCall (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1488:12)
-     at Command._parseCommand (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1603:27)
-     at /Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1367:27
-     at Command._chainOrCall (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1488:12) {
-   code: 'ERR_SOCKET_BAD_PORT'
- }
- 
- Node.js v24.12.0
```

### trap-018-dev

Arguments: `dev src/mocks/mock.json --api-port 4000 --ui-port -7`

at stderr (lines missing), line 1, length 1538 expected, 102 got

stderr:

```diff
- node:net:2091
-     validatePort(options.port, 'options.port');
-     ^
- 
  RangeError [ERR_SOCKET_BAD_PORT]: options.port should be >= 0 and < 65536. Received type number (-7).
-     at Server.listen (node:net:2091:5)
-     at app.listen (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/express@5.2.1/node_modules/express/lib/application.js:605:24)
-     at startEditorServer (file:///Users/rdlghifary/Documents/projects/view-api/src/editor/server.js:54:7)
-     at Command.<anonymous> (file:///Users/rdlghifary/Documents/projects/view-api/bin/mock-runner.js:35:5)
-     at Command.listener [as _actionHandler] (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:568:17)
-     at /Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1604:14
-     at Command._chainOrCall (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1488:12)
-     at Command._parseCommand (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1603:27)
-     at /Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1367:27
-     at Command._chainOrCall (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1488:12) {
-   code: 'ERR_SOCKET_BAD_PORT'
- }
- 
- Node.js v24.12.0
```

### trap-031-dev

Arguments: `dev --api-port -1 --ui-port 9000`

at stderr (lines missing), line 1, length 1532 expected, 102 got

stderr:

```diff
- node:net:2091
-     validatePort(options.port, 'options.port');
-     ^
- 
  RangeError [ERR_SOCKET_BAD_PORT]: options.port should be >= 0 and < 65536. Received type number (-1).
-     at Server.listen (node:net:2091:5)
-     at app.listen (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/express@5.2.1/node_modules/express/lib/application.js:605:24)
-     at startApiServer (file:///Users/rdlghifary/Documents/projects/view-api/src/api/server.js:17:7)
-     at Command.<anonymous> (file:///Users/rdlghifary/Documents/projects/view-api/bin/mock-runner.js:34:5)
-     at Command.listener [as _actionHandler] (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:568:17)
-     at /Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1604:14
-     at Command._chainOrCall (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1488:12)
-     at Command._parseCommand (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1603:27)
-     at /Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1367:27
-     at Command._chainOrCall (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1488:12) {
-   code: 'ERR_SOCKET_BAD_PORT'
- }
- 
- Node.js v24.12.0
```

### trap-033-dev

Arguments: `dev src/mocks/mock.json --api-port -1 --ui-port 4001`

at stderr (lines missing), line 1, length 1532 expected, 102 got

stderr:

```diff
- node:net:2091
-     validatePort(options.port, 'options.port');
-     ^
- 
  RangeError [ERR_SOCKET_BAD_PORT]: options.port should be >= 0 and < 65536. Received type number (-1).
-     at Server.listen (node:net:2091:5)
-     at app.listen (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/express@5.2.1/node_modules/express/lib/application.js:605:24)
-     at startApiServer (file:///Users/rdlghifary/Documents/projects/view-api/src/api/server.js:17:7)
-     at Command.<anonymous> (file:///Users/rdlghifary/Documents/projects/view-api/bin/mock-runner.js:34:5)
-     at Command.listener [as _actionHandler] (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:568:17)
-     at /Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1604:14
-     at Command._chainOrCall (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1488:12)
-     at Command._parseCommand (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1603:27)
-     at /Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1367:27
-     at Command._chainOrCall (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1488:12) {
-   code: 'ERR_SOCKET_BAD_PORT'
- }
- 
- Node.js v24.12.0
```

### trap-035-dev

Arguments: `dev --api-port 9000 --ui-port -1`

at stderr (lines missing), line 1, length 1538 expected, 102 got

stderr:

```diff
- node:net:2091
-     validatePort(options.port, 'options.port');
-     ^
- 
  RangeError [ERR_SOCKET_BAD_PORT]: options.port should be >= 0 and < 65536. Received type number (-1).
-     at Server.listen (node:net:2091:5)
-     at app.listen (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/express@5.2.1/node_modules/express/lib/application.js:605:24)
-     at startEditorServer (file:///Users/rdlghifary/Documents/projects/view-api/src/editor/server.js:54:7)
-     at Command.<anonymous> (file:///Users/rdlghifary/Documents/projects/view-api/bin/mock-runner.js:35:5)
-     at Command.listener [as _actionHandler] (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:568:17)
-     at /Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1604:14
-     at Command._chainOrCall (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1488:12)
-     at Command._parseCommand (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1603:27)
-     at /Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1367:27
-     at Command._chainOrCall (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1488:12) {
-   code: 'ERR_SOCKET_BAD_PORT'
- }
- 
- Node.js v24.12.0
```

### trap-037-dev

Arguments: `dev src/mocks/mock.json --api-port 4000 --ui-port -1`

at stderr (lines missing), line 1, length 1538 expected, 102 got

stderr:

```diff
- node:net:2091
-     validatePort(options.port, 'options.port');
-     ^
- 
  RangeError [ERR_SOCKET_BAD_PORT]: options.port should be >= 0 and < 65536. Received type number (-1).
-     at Server.listen (node:net:2091:5)
-     at app.listen (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/express@5.2.1/node_modules/express/lib/application.js:605:24)
-     at startEditorServer (file:///Users/rdlghifary/Documents/projects/view-api/src/editor/server.js:54:7)
-     at Command.<anonymous> (file:///Users/rdlghifary/Documents/projects/view-api/bin/mock-runner.js:35:5)
-     at Command.listener [as _actionHandler] (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:568:17)
-     at /Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1604:14
-     at Command._chainOrCall (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1488:12)
-     at Command._parseCommand (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1603:27)
-     at /Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1367:27
-     at Command._chainOrCall (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1488:12) {
-   code: 'ERR_SOCKET_BAD_PORT'
- }
- 
- Node.js v24.12.0
```

### trap-039-dev

Arguments: `dev --api-port 2147483648 --ui-port 9000`

at stderr (lines missing), line 1, length 1540 expected, 110 got

stderr:

```diff
- node:net:2091
-     validatePort(options.port, 'options.port');
-     ^
- 
  RangeError [ERR_SOCKET_BAD_PORT]: options.port should be >= 0 and < 65536. Received type number (2147483648).
-     at Server.listen (node:net:2091:5)
-     at app.listen (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/express@5.2.1/node_modules/express/lib/application.js:605:24)
-     at startApiServer (file:///Users/rdlghifary/Documents/projects/view-api/src/api/server.js:17:7)
-     at Command.<anonymous> (file:///Users/rdlghifary/Documents/projects/view-api/bin/mock-runner.js:34:5)
-     at Command.listener [as _actionHandler] (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:568:17)
-     at /Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1604:14
-     at Command._chainOrCall (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1488:12)
-     at Command._parseCommand (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1603:27)
-     at /Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1367:27
-     at Command._chainOrCall (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1488:12) {
-   code: 'ERR_SOCKET_BAD_PORT'
- }
- 
- Node.js v24.12.0
```

### trap-041-dev

Arguments: `dev src/mocks/mock.json --api-port 2147483648 --ui-port 4001`

at stderr (lines missing), line 1, length 1540 expected, 110 got

stderr:

```diff
- node:net:2091
-     validatePort(options.port, 'options.port');
-     ^
- 
  RangeError [ERR_SOCKET_BAD_PORT]: options.port should be >= 0 and < 65536. Received type number (2147483648).
-     at Server.listen (node:net:2091:5)
-     at app.listen (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/express@5.2.1/node_modules/express/lib/application.js:605:24)
-     at startApiServer (file:///Users/rdlghifary/Documents/projects/view-api/src/api/server.js:17:7)
-     at Command.<anonymous> (file:///Users/rdlghifary/Documents/projects/view-api/bin/mock-runner.js:34:5)
-     at Command.listener [as _actionHandler] (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:568:17)
-     at /Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1604:14
-     at Command._chainOrCall (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1488:12)
-     at Command._parseCommand (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1603:27)
-     at /Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1367:27
-     at Command._chainOrCall (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1488:12) {
-   code: 'ERR_SOCKET_BAD_PORT'
- }
- 
- Node.js v24.12.0
```

### trap-043-dev

Arguments: `dev --api-port 9000 --ui-port 2147483648`

at stderr (lines missing), line 1, length 1546 expected, 110 got

stderr:

```diff
- node:net:2091
-     validatePort(options.port, 'options.port');
-     ^
- 
  RangeError [ERR_SOCKET_BAD_PORT]: options.port should be >= 0 and < 65536. Received type number (2147483648).
-     at Server.listen (node:net:2091:5)
-     at app.listen (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/express@5.2.1/node_modules/express/lib/application.js:605:24)
-     at startEditorServer (file:///Users/rdlghifary/Documents/projects/view-api/src/editor/server.js:54:7)
-     at Command.<anonymous> (file:///Users/rdlghifary/Documents/projects/view-api/bin/mock-runner.js:35:5)
-     at Command.listener [as _actionHandler] (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:568:17)
-     at /Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1604:14
-     at Command._chainOrCall (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1488:12)
-     at Command._parseCommand (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1603:27)
-     at /Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1367:27
-     at Command._chainOrCall (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1488:12) {
-   code: 'ERR_SOCKET_BAD_PORT'
- }
- 
- Node.js v24.12.0
```

### trap-045-dev

Arguments: `dev src/mocks/mock.json --api-port 4000 --ui-port 2147483648`

at stderr (lines missing), line 1, length 1546 expected, 110 got

stderr:

```diff
- node:net:2091
-     validatePort(options.port, 'options.port');
-     ^
- 
  RangeError [ERR_SOCKET_BAD_PORT]: options.port should be >= 0 and < 65536. Received type number (2147483648).
-     at Server.listen (node:net:2091:5)
-     at app.listen (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/express@5.2.1/node_modules/express/lib/application.js:605:24)
-     at startEditorServer (file:///Users/rdlghifary/Documents/projects/view-api/src/editor/server.js:54:7)
-     at Command.<anonymous> (file:///Users/rdlghifary/Documents/projects/view-api/bin/mock-runner.js:35:5)
-     at Command.listener [as _actionHandler] (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:568:17)
-     at /Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1604:14
-     at Command._chainOrCall (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1488:12)
-     at Command._parseCommand (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1603:27)
-     at /Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1367:27
-     at Command._chainOrCall (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1488:12) {
-   code: 'ERR_SOCKET_BAD_PORT'
- }
- 
- Node.js v24.12.0
```

### trap-047-dev

Arguments: `dev --api-port 9007199254740993 --ui-port 9000`

at stderr, line 1, column 1, char 0: expected "⟨n⟩ode:net:2091", got "⟨R⟩angeError [ERR_S…"

stderr:

```diff
- node:net:2091
-     validatePort(options.port, 'options.port');
-     ^
- 
- RangeError [ERR_SOCKET_BAD_PORT]: options.port should be >= 0 and < 65536. Received type number (9007199254740992).
-     at Server.listen (node:net:2091:5)
-     at app.listen (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/express@5.2.1/node_modules/express/lib/application.js:605:24)
-     at startApiServer (file:///Users/rdlghifary/Documents/projects/view-api/src/api/server.js:17:7)
-     at Command.<anonymous> (file:///Users/rdlghifary/Documents/projects/view-api/bin/mock-runner.js:34:5)
-     at Command.listener [as _actionHandler] (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:568:17)
-     at /Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1604:14
-     at Command._chainOrCall (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1488:12)
-     at Command._parseCommand (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1603:27)
-     at /Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1367:27
-     at Command._chainOrCall (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1488:12) {
-   code: 'ERR_SOCKET_BAD_PORT'
- }
- 
- Node.js v24.12.0
+ RangeError [ERR_SOCKET_BAD_PORT]: options.port should be >= 0 and < 65536. Received type number (9007199254740993).
```

### trap-049-dev

Arguments: `dev src/mocks/mock.json --api-port 9007199254740993 --ui-port 4001`

at stderr, line 1, column 1, char 0: expected "⟨n⟩ode:net:2091", got "⟨R⟩angeError [ERR_S…"

stderr:

```diff
- node:net:2091
-     validatePort(options.port, 'options.port');
-     ^
- 
- RangeError [ERR_SOCKET_BAD_PORT]: options.port should be >= 0 and < 65536. Received type number (9007199254740992).
-     at Server.listen (node:net:2091:5)
-     at app.listen (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/express@5.2.1/node_modules/express/lib/application.js:605:24)
-     at startApiServer (file:///Users/rdlghifary/Documents/projects/view-api/src/api/server.js:17:7)
-     at Command.<anonymous> (file:///Users/rdlghifary/Documents/projects/view-api/bin/mock-runner.js:34:5)
-     at Command.listener [as _actionHandler] (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:568:17)
-     at /Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1604:14
-     at Command._chainOrCall (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1488:12)
-     at Command._parseCommand (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1603:27)
-     at /Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1367:27
-     at Command._chainOrCall (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1488:12) {
-   code: 'ERR_SOCKET_BAD_PORT'
- }
- 
- Node.js v24.12.0
+ RangeError [ERR_SOCKET_BAD_PORT]: options.port should be >= 0 and < 65536. Received type number (9007199254740993).
```

### trap-051-dev

Arguments: `dev --api-port 9000 --ui-port 9007199254740993`

at stderr, line 1, column 1, char 0: expected "⟨n⟩ode:net:2091", got "⟨R⟩angeError [ERR_S…"

stderr:

```diff
- node:net:2091
-     validatePort(options.port, 'options.port');
-     ^
- 
- RangeError [ERR_SOCKET_BAD_PORT]: options.port should be >= 0 and < 65536. Received type number (9007199254740992).
-     at Server.listen (node:net:2091:5)
-     at app.listen (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/express@5.2.1/node_modules/express/lib/application.js:605:24)
-     at startEditorServer (file:///Users/rdlghifary/Documents/projects/view-api/src/editor/server.js:54:7)
-     at Command.<anonymous> (file:///Users/rdlghifary/Documents/projects/view-api/bin/mock-runner.js:35:5)
-     at Command.listener [as _actionHandler] (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:568:17)
-     at /Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1604:14
-     at Command._chainOrCall (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1488:12)
-     at Command._parseCommand (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1603:27)
-     at /Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1367:27
-     at Command._chainOrCall (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1488:12) {
-   code: 'ERR_SOCKET_BAD_PORT'
- }
- 
- Node.js v24.12.0
+ RangeError [ERR_SOCKET_BAD_PORT]: options.port should be >= 0 and < 65536. Received type number (9007199254740993).
```

### trap-052-dev

Arguments: `dev src/mocks/mock.json --api-port 4000 --ui-port 9007199254740993`

at stderr, line 1, column 1, char 0: expected "⟨n⟩ode:net:2091", got "⟨R⟩angeError [ERR_S…"

stderr:

```diff
- node:net:2091
-     validatePort(options.port, 'options.port');
-     ^
- 
- RangeError [ERR_SOCKET_BAD_PORT]: options.port should be >= 0 and < 65536. Received type number (9007199254740992).
-     at Server.listen (node:net:2091:5)
-     at app.listen (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/express@5.2.1/node_modules/express/lib/application.js:605:24)
-     at startEditorServer (file:///Users/rdlghifary/Documents/projects/view-api/src/editor/server.js:54:7)
-     at Command.<anonymous> (file:///Users/rdlghifary/Documents/projects/view-api/bin/mock-runner.js:35:5)
-     at Command.listener [as _actionHandler] (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:568:17)
-     at /Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1604:14
-     at Command._chainOrCall (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1488:12)
-     at Command._parseCommand (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1603:27)
-     at /Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1367:27
-     at Command._chainOrCall (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1488:12) {
-   code: 'ERR_SOCKET_BAD_PORT'
- }
- 
- Node.js v24.12.0
+ RangeError [ERR_SOCKET_BAD_PORT]: options.port should be >= 0 and < 65536. Received type number (9007199254740993).
```

### trap-053-dev

Arguments: `dev --api-port 9223372036854775807 --ui-port 9000`

at stderr, line 1, column 1, char 0: expected "⟨n⟩ode:net:2091", got "⟨R⟩angeError [ERR_S…"

stderr:

```diff
- node:net:2091
-     validatePort(options.port, 'options.port');
-     ^
- 
- RangeError [ERR_SOCKET_BAD_PORT]: options.port should be >= 0 and < 65536. Received type number (9223372036854776000).
-     at Server.listen (node:net:2091:5)
-     at app.listen (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/express@5.2.1/node_modules/express/lib/application.js:605:24)
-     at startApiServer (file:///Users/rdlghifary/Documents/projects/view-api/src/api/server.js:17:7)
-     at Command.<anonymous> (file:///Users/rdlghifary/Documents/projects/view-api/bin/mock-runner.js:34:5)
-     at Command.listener [as _actionHandler] (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:568:17)
-     at /Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1604:14
-     at Command._chainOrCall (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1488:12)
-     at Command._parseCommand (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1603:27)
-     at /Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1367:27
-     at Command._chainOrCall (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1488:12) {
-   code: 'ERR_SOCKET_BAD_PORT'
- }
- 
- Node.js v24.12.0
+ RangeError [ERR_SOCKET_BAD_PORT]: options.port should be >= 0 and < 65536. Received type number (9223372036854775807).
```

### trap-054-dev

Arguments: `dev src/mocks/mock.json --api-port 9223372036854775807 --ui-port 4001`

at stderr, line 1, column 1, char 0: expected "⟨n⟩ode:net:2091", got "⟨R⟩angeError [ERR_S…"

stderr:

```diff
- node:net:2091
-     validatePort(options.port, 'options.port');
-     ^
- 
- RangeError [ERR_SOCKET_BAD_PORT]: options.port should be >= 0 and < 65536. Received type number (9223372036854776000).
-     at Server.listen (node:net:2091:5)
-     at app.listen (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/express@5.2.1/node_modules/express/lib/application.js:605:24)
-     at startApiServer (file:///Users/rdlghifary/Documents/projects/view-api/src/api/server.js:17:7)
-     at Command.<anonymous> (file:///Users/rdlghifary/Documents/projects/view-api/bin/mock-runner.js:34:5)
-     at Command.listener [as _actionHandler] (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:568:17)
-     at /Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1604:14
-     at Command._chainOrCall (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1488:12)
-     at Command._parseCommand (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1603:27)
-     at /Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1367:27
-     at Command._chainOrCall (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1488:12) {
-   code: 'ERR_SOCKET_BAD_PORT'
- }
- 
- Node.js v24.12.0
+ RangeError [ERR_SOCKET_BAD_PORT]: options.port should be >= 0 and < 65536. Received type number (9223372036854775807).
```

### trap-055-dev

Arguments: `dev --api-port 9000 --ui-port 9223372036854775807`

at stderr, line 1, column 1, char 0: expected "⟨n⟩ode:net:2091", got "⟨R⟩angeError [ERR_S…"

stderr:

```diff
- node:net:2091
-     validatePort(options.port, 'options.port');
-     ^
- 
- RangeError [ERR_SOCKET_BAD_PORT]: options.port should be >= 0 and < 65536. Received type number (9223372036854776000).
-     at Server.listen (node:net:2091:5)
-     at app.listen (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/express@5.2.1/node_modules/express/lib/application.js:605:24)
-     at startEditorServer (file:///Users/rdlghifary/Documents/projects/view-api/src/editor/server.js:54:7)
-     at Command.<anonymous> (file:///Users/rdlghifary/Documents/projects/view-api/bin/mock-runner.js:35:5)
-     at Command.listener [as _actionHandler] (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:568:17)
-     at /Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1604:14
-     at Command._chainOrCall (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1488:12)
-     at Command._parseCommand (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1603:27)
-     at /Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1367:27
-     at Command._chainOrCall (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1488:12) {
-   code: 'ERR_SOCKET_BAD_PORT'
- }
- 
- Node.js v24.12.0
+ RangeError [ERR_SOCKET_BAD_PORT]: options.port should be >= 0 and < 65536. Received type number (9223372036854775807).
```

### trap-056-dev

Arguments: `dev src/mocks/mock.json --api-port 4000 --ui-port 9223372036854775807`

at stderr, line 1, column 1, char 0: expected "⟨n⟩ode:net:2091", got "⟨R⟩angeError [ERR_S…"

stderr:

```diff
- node:net:2091
-     validatePort(options.port, 'options.port');
-     ^
- 
- RangeError [ERR_SOCKET_BAD_PORT]: options.port should be >= 0 and < 65536. Received type number (9223372036854776000).
-     at Server.listen (node:net:2091:5)
-     at app.listen (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/express@5.2.1/node_modules/express/lib/application.js:605:24)
-     at startEditorServer (file:///Users/rdlghifary/Documents/projects/view-api/src/editor/server.js:54:7)
-     at Command.<anonymous> (file:///Users/rdlghifary/Documents/projects/view-api/bin/mock-runner.js:35:5)
-     at Command.listener [as _actionHandler] (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:568:17)
-     at /Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1604:14
-     at Command._chainOrCall (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1488:12)
-     at Command._parseCommand (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1603:27)
-     at /Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1367:27
-     at Command._chainOrCall (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1488:12) {
-   code: 'ERR_SOCKET_BAD_PORT'
- }
- 
- Node.js v24.12.0
+ RangeError [ERR_SOCKET_BAD_PORT]: options.port should be >= 0 and < 65536. Received type number (9223372036854775807).
```

### trap-057-dev

Arguments: `dev --api-port -9223372036854775808 --ui-port 9000`

at stderr, line 1, column 1, char 0: expected "⟨n⟩ode:net:2091", got "⟨R⟩angeError [ERR_S…"

stderr:

```diff
- node:net:2091
-     validatePort(options.port, 'options.port');
-     ^
- 
- RangeError [ERR_SOCKET_BAD_PORT]: options.port should be >= 0 and < 65536. Received type number (-9223372036854776000).
-     at Server.listen (node:net:2091:5)
-     at app.listen (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/express@5.2.1/node_modules/express/lib/application.js:605:24)
-     at startApiServer (file:///Users/rdlghifary/Documents/projects/view-api/src/api/server.js:17:7)
-     at Command.<anonymous> (file:///Users/rdlghifary/Documents/projects/view-api/bin/mock-runner.js:34:5)
-     at Command.listener [as _actionHandler] (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:568:17)
-     at /Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1604:14
-     at Command._chainOrCall (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1488:12)
-     at Command._parseCommand (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1603:27)
-     at /Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1367:27
-     at Command._chainOrCall (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1488:12) {
-   code: 'ERR_SOCKET_BAD_PORT'
- }
- 
- Node.js v24.12.0
+ RangeError [ERR_SOCKET_BAD_PORT]: options.port should be >= 0 and < 65536. Received type number (-9223372036854775808).
```

### trap-058-dev

Arguments: `dev src/mocks/mock.json --api-port -9223372036854775808 --ui-port 4001`

at stderr, line 1, column 1, char 0: expected "⟨n⟩ode:net:2091", got "⟨R⟩angeError [ERR_S…"

stderr:

```diff
- node:net:2091
-     validatePort(options.port, 'options.port');
-     ^
- 
- RangeError [ERR_SOCKET_BAD_PORT]: options.port should be >= 0 and < 65536. Received type number (-9223372036854776000).
-     at Server.listen (node:net:2091:5)
-     at app.listen (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/express@5.2.1/node_modules/express/lib/application.js:605:24)
-     at startApiServer (file:///Users/rdlghifary/Documents/projects/view-api/src/api/server.js:17:7)
-     at Command.<anonymous> (file:///Users/rdlghifary/Documents/projects/view-api/bin/mock-runner.js:34:5)
-     at Command.listener [as _actionHandler] (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:568:17)
-     at /Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1604:14
-     at Command._chainOrCall (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1488:12)
-     at Command._parseCommand (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1603:27)
-     at /Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1367:27
-     at Command._chainOrCall (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1488:12) {
-   code: 'ERR_SOCKET_BAD_PORT'
- }
- 
- Node.js v24.12.0
+ RangeError [ERR_SOCKET_BAD_PORT]: options.port should be >= 0 and < 65536. Received type number (-9223372036854775808).
```

### trap-059-dev

Arguments: `dev --api-port 9000 --ui-port -9223372036854775808`

at stderr, line 1, column 1, char 0: expected "⟨n⟩ode:net:2091", got "⟨R⟩angeError [ERR_S…"

stderr:

```diff
- node:net:2091
-     validatePort(options.port, 'options.port');
-     ^
- 
- RangeError [ERR_SOCKET_BAD_PORT]: options.port should be >= 0 and < 65536. Received type number (-9223372036854776000).
-     at Server.listen (node:net:2091:5)
-     at app.listen (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/express@5.2.1/node_modules/express/lib/application.js:605:24)
-     at startEditorServer (file:///Users/rdlghifary/Documents/projects/view-api/src/editor/server.js:54:7)
-     at Command.<anonymous> (file:///Users/rdlghifary/Documents/projects/view-api/bin/mock-runner.js:35:5)
-     at Command.listener [as _actionHandler] (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:568:17)
-     at /Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1604:14
-     at Command._chainOrCall (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1488:12)
-     at Command._parseCommand (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1603:27)
-     at /Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1367:27
-     at Command._chainOrCall (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1488:12) {
-   code: 'ERR_SOCKET_BAD_PORT'
- }
- 
- Node.js v24.12.0
+ RangeError [ERR_SOCKET_BAD_PORT]: options.port should be >= 0 and < 65536. Received type number (-9223372036854775808).
```

### trap-060-dev

Arguments: `dev src/mocks/mock.json --api-port 4000 --ui-port -9223372036854775808`

at stderr, line 1, column 1, char 0: expected "⟨n⟩ode:net:2091", got "⟨R⟩angeError [ERR_S…"

stderr:

```diff
- node:net:2091
-     validatePort(options.port, 'options.port');
-     ^
- 
- RangeError [ERR_SOCKET_BAD_PORT]: options.port should be >= 0 and < 65536. Received type number (-9223372036854776000).
-     at Server.listen (node:net:2091:5)
-     at app.listen (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/express@5.2.1/node_modules/express/lib/application.js:605:24)
-     at startEditorServer (file:///Users/rdlghifary/Documents/projects/view-api/src/editor/server.js:54:7)
-     at Command.<anonymous> (file:///Users/rdlghifary/Documents/projects/view-api/bin/mock-runner.js:35:5)
-     at Command.listener [as _actionHandler] (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:568:17)
-     at /Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1604:14
-     at Command._chainOrCall (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1488:12)
-     at Command._parseCommand (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1603:27)
-     at /Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1367:27
-     at Command._chainOrCall (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1488:12) {
-   code: 'ERR_SOCKET_BAD_PORT'
- }
- 
- Node.js v24.12.0
+ RangeError [ERR_SOCKET_BAD_PORT]: options.port should be >= 0 and < 65536. Received type number (-9223372036854775808).
```

### trap-061-dev

Arguments: `dev --api-port 18446744073709551616 --ui-port 9000`

at stderr, line 1, column 1, char 0: expected "⟨n⟩ode:net:2091", got "⟨R⟩angeError [ERR_S…"

stderr:

```diff
- node:net:2091
-     validatePort(options.port, 'options.port');
-     ^
- 
- RangeError [ERR_SOCKET_BAD_PORT]: options.port should be >= 0 and < 65536. Received type number (18446744073709552000).
-     at Server.listen (node:net:2091:5)
-     at app.listen (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/express@5.2.1/node_modules/express/lib/application.js:605:24)
-     at startApiServer (file:///Users/rdlghifary/Documents/projects/view-api/src/api/server.js:17:7)
-     at Command.<anonymous> (file:///Users/rdlghifary/Documents/projects/view-api/bin/mock-runner.js:34:5)
-     at Command.listener [as _actionHandler] (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:568:17)
-     at /Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1604:14
-     at Command._chainOrCall (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1488:12)
-     at Command._parseCommand (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1603:27)
-     at /Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1367:27
-     at Command._chainOrCall (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1488:12) {
-   code: 'ERR_SOCKET_BAD_PORT'
- }
- 
- Node.js v24.12.0
+ RangeError [ERR_SOCKET_BAD_PORT]: options.port should be >= 0 and < 65536. Received 18446744073709551616.
```

### trap-062-dev

Arguments: `dev src/mocks/mock.json --api-port 18446744073709551616 --ui-port 4001`

at stderr, line 1, column 1, char 0: expected "⟨n⟩ode:net:2091", got "⟨R⟩angeError [ERR_S…"

stderr:

```diff
- node:net:2091
-     validatePort(options.port, 'options.port');
-     ^
- 
- RangeError [ERR_SOCKET_BAD_PORT]: options.port should be >= 0 and < 65536. Received type number (18446744073709552000).
-     at Server.listen (node:net:2091:5)
-     at app.listen (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/express@5.2.1/node_modules/express/lib/application.js:605:24)
-     at startApiServer (file:///Users/rdlghifary/Documents/projects/view-api/src/api/server.js:17:7)
-     at Command.<anonymous> (file:///Users/rdlghifary/Documents/projects/view-api/bin/mock-runner.js:34:5)
-     at Command.listener [as _actionHandler] (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:568:17)
-     at /Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1604:14
-     at Command._chainOrCall (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1488:12)
-     at Command._parseCommand (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1603:27)
-     at /Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1367:27
-     at Command._chainOrCall (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1488:12) {
-   code: 'ERR_SOCKET_BAD_PORT'
- }
- 
- Node.js v24.12.0
+ RangeError [ERR_SOCKET_BAD_PORT]: options.port should be >= 0 and < 65536. Received 18446744073709551616.
```

### trap-063-dev

Arguments: `dev --api-port 9000 --ui-port 18446744073709551616`

at stderr, line 1, column 1, char 0: expected "⟨n⟩ode:net:2091", got "⟨R⟩angeError [ERR_S…"

stderr:

```diff
- node:net:2091
-     validatePort(options.port, 'options.port');
-     ^
- 
- RangeError [ERR_SOCKET_BAD_PORT]: options.port should be >= 0 and < 65536. Received type number (18446744073709552000).
-     at Server.listen (node:net:2091:5)
-     at app.listen (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/express@5.2.1/node_modules/express/lib/application.js:605:24)
-     at startEditorServer (file:///Users/rdlghifary/Documents/projects/view-api/src/editor/server.js:54:7)
-     at Command.<anonymous> (file:///Users/rdlghifary/Documents/projects/view-api/bin/mock-runner.js:35:5)
-     at Command.listener [as _actionHandler] (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:568:17)
-     at /Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1604:14
-     at Command._chainOrCall (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1488:12)
-     at Command._parseCommand (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1603:27)
-     at /Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1367:27
-     at Command._chainOrCall (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1488:12) {
-   code: 'ERR_SOCKET_BAD_PORT'
- }
- 
- Node.js v24.12.0
+ RangeError [ERR_SOCKET_BAD_PORT]: options.port should be >= 0 and < 65536. Received 18446744073709551616.
```

### trap-064-dev

Arguments: `dev src/mocks/mock.json --api-port 4000 --ui-port 18446744073709551616`

at stderr, line 1, column 1, char 0: expected "⟨n⟩ode:net:2091", got "⟨R⟩angeError [ERR_S…"

stderr:

```diff
- node:net:2091
-     validatePort(options.port, 'options.port');
-     ^
- 
- RangeError [ERR_SOCKET_BAD_PORT]: options.port should be >= 0 and < 65536. Received type number (18446744073709552000).
-     at Server.listen (node:net:2091:5)
-     at app.listen (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/express@5.2.1/node_modules/express/lib/application.js:605:24)
-     at startEditorServer (file:///Users/rdlghifary/Documents/projects/view-api/src/editor/server.js:54:7)
-     at Command.<anonymous> (file:///Users/rdlghifary/Documents/projects/view-api/bin/mock-runner.js:35:5)
-     at Command.listener [as _actionHandler] (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:568:17)
-     at /Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1604:14
-     at Command._chainOrCall (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1488:12)
-     at Command._parseCommand (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1603:27)
-     at /Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1367:27
-     at Command._chainOrCall (/Users/rdlghifary/Documents/projects/view-api/node_modules/.pnpm/commander@14.0.2/node_modules/commander/lib/command.js:1488:12) {
-   code: 'ERR_SOCKET_BAD_PORT'
- }
- 
- Node.js v24.12.0
+ RangeError [ERR_SOCKET_BAD_PORT]: options.port should be >= 0 and < 65536. Received 18446744073709551616.
```
