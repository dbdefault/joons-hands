# JOONS Hands 261218

Maintainers: see the [standalone maintenance guide](MAINTENANCE.md).
First diagnostic: `joons-hands list` prints the wrapper catalog without
starting a browser, taking a screenshot, or controlling the desktop.
To check the 23 program entries on one host, use `joons-hands programs` or
call the read-only MCP tool `hands.programs` with `{}` on that host.
`found` means the file was located. `missing` means no candidate was found.
`unusable` indicates an inaccessible entry, a directory, or a failed
Linux execute-permission check. Fix the indicated override or PATH and
check again. This does not launch anything, test browser dependencies,
verify desktop access, or grant permission to run another tool.

JOONS 3.0 module for browser control, computer control, and
screenshots. Every pure open-source program is exposed as its
own MCP tool and called as-is: no merging, no ranking, no
custom judgment code. The raw exit code is preserved. Each output stream contains up to
32,768 decoded characters. Check `truncated` before relying on complete
output. Any nonzero exit is marked as an MCP error. A missing or unusable
program returns `NOT_CONFIGURED` with the original reason. Calls time out
after 120 seconds if the wrapped program does not exit.

## Tools

Computer control: `hands.cua` (background, does not take cursor
or focus), `hands.opendive`, `hands.agent_s`, `hands.windows_mcp`,
`hands.nexus`.

Browser: `browser.playwright_mcp`, `browser.devtools_mcp`,
`browser.aside`, `browser.browser_use`, `browser.stagehand`,
`browser.skyvern`, `browser.nanobrowser`.

Headless server browser: `browser.lightpanda`, `browser.steel`,
`browser.playwright_headless`.

For `browser.lightpanda`, choose a finite `fetch` command. The wrapper waits for
exit and returns captured output. Lightpanda's [CDP server](https://github.com/lightpanda-io/browser#start-a-cdp-server)
runs until stopped and requires a separate client. Hands returns no session handle.

Screenshot: `screen.sharex`, `screen.flameshot` (Windows),
`screen.grim`, `screen.scrot`, `screen.maim` (Linux),
`screen.shot_scraper`, `screen.playwright`, `screen.xcap`.

A listed tool is not proof that the program is installed on every host.
Call `hands.programs` on the selected PC before relying on a wrapper.
Windows-oriented tools (`hands.windows_mcp`, `hands.nexus`, `screen.sharex`)
need a Windows session. `screen.grim` needs Linux Wayland; `screen.scrot`
and `screen.maim` need Linux X11.

## Rules

- State-changing tools require user approval: pass
  `confirm: true` only after the user approves.
- Arguments are passed one by one, never joined into a shell
  string.
- A missing program errors by name. Set
  `JOONS_HANDS_<NAME>_CMD` to its path if it is not on PATH.
- Installing the pure programs is out of scope for this module.

## Playwright setup

The Playwright tools only wrap the installed programs; both the
CLI and its browser binaries must exist on the host that runs
joons-hands (a missing program or browser errors by name):

```
npm install -g playwright @playwright/mcp
playwright install chromium        # Windows / macOS
playwright install --with-deps chromium   # Linux server
```

If the service account PATH does not include the npm global bin
directory, set `JOONS_HANDS_PLAYWRIGHT_CMD`,
`JOONS_HANDS_PLAYWRIGHT_SHOT_CMD` and
`JOONS_HANDS_PLAYWRIGHT_MCP_CMD` to the absolute program paths in
the module environment. Verify with `playwright --version`,
`playwright-mcp --version` and a `screen.playwright` screenshot
call only in an approved test environment. When the screenshot override
is empty or unset, the wrapper tries the general Playwright override first.
The screenshot CLI accepts separate arguments such as
`["screenshot", "<url>", "<out.png>"]`. Confirm the destination before
approving Playwright, grim, scrot, maim, Flameshot or shot-scraper captures.
For ShareX, check the configured post-capture tasks and any upload destination
before giving approval.

## Usage

```
joons-hands list
joons-hands run screen.flameshot --confirm -- full --path ./captures
joons-hands run hands.cua --confirm -- <args>
joons-hands serve   # MCP over stdio
```

MIT license. Rust edition 2024.

## Mixed tool contracts

State-changing tools are declared `metadata_only` in `module.json` with their
exact `input_schema`; live annotations set readOnlyHint false and
destructiveHint true, and probes never invoke them. Read-only tools answer
`JOONS_CONTRACT_PROBE=1` with an isolated probe response and execute no live
program. Run `joons-developer check --server target/release/joons-hands --contract hands.contract.json --module module.json` (append `.exe` on Windows).
