# JOONS Hands: AI maintainer guide

## Scope and first diagnostic

`joons-hands list` prints the local catalog without launching a browser,
capturing a screen or controlling a desktop. It is not an installation or
capability check. Use `joons-hands programs` or call `hands.programs` on the
selected host for a fresh, read-only file lookup of the 23 wrappers. The
report includes static names and the name of any override variable in use.
It omits search paths and configured values. Windows lookup checks files,
including the default .exe suffix. Linux checks effective execute permission.
An entry may still fail at runtime. For example, the underlying driver or
interactive session might be missing. The lookup accepts no user-supplied
paths. It tolerates the ignored boolean `confirm` supplied by some gateways.
See [README](README.md), [AGENTS](AGENTS.md), and
[STANDARD](STANDARD.md).

## Architecture and dependencies

[`src/main.rs`](src/main.rs) implements `list`, `programs`, `run` and stdio `serve`;
[`src/mcp.rs`](src/mcp.rs) supplies schemas, tool annotations and MCP
dispatch; [`src/tools.rs`](src/tools.rs), especially `PROGRAMS` and `run`,
launches each independent external executable with individual argv entries
and null stdin. It is not a browser, desktop driver or screen-capture
implementation, and does not install those programs. A wrapper entry alone
does not prove that a corresponding CLI, service, browser or graphical session
is installed or usable. [`module.json`](module.json) and
[`hands.contract.json`](hands.contract.json) record integration metadata.
[`Cargo.toml`](Cargo.toml) specifies Rust edition 2024, Tokio, clap, serde and
rmcp 3.16.0. Windows and Linux x86_64 are stated targets, not a guarantee that
every external program supports both.

## Tool inventory and arguments

The 23 wrappers have optional MCP `args` (array of strings) and `confirm` (boolean),
with no extra properties. CLI uses `run TOOL [--confirm] -- ARGS`.
Each row passes args directly to the named executable, with no fixed
subcommand; check the installed program's own interface and version.
`JOONS_HANDS_<suffix>_CMD` overrides its executable path, not a shell command
line. R means wrapper-classified read-only, not guaranteed absence of
filesystem writes, network traffic or privacy impact.

| Tool | Executable | Override suffix | Class |
|---|---|---|---|
| `hands.cua` | `cua` | `CUA` | approval |
| `hands.opendive` | `opendive` | `OPENDIVE` | approval |
| `hands.agent_s` | `agent-s` | `AGENT_S` | approval |
| `hands.windows_mcp` | `windows-mcp` | `WINDOWS_MCP` | approval |
| `hands.nexus` | `nexus-windows` | `NEXUS` | approval |
| `browser.playwright_mcp` | `playwright-mcp` | `PLAYWRIGHT_MCP` | approval |
| `browser.devtools_mcp` | `chrome-devtools-mcp` | `DEVTOOLS_MCP` | approval |
| `browser.aside` | `aside` | `ASIDE` | approval |
| `browser.browser_use` | `browser-use` | `BROWSER_USE` | approval |
| `browser.stagehand` | `stagehand` | `STAGEHAND` | approval |
| `browser.skyvern` | `skyvern` | `SKYVERN` | approval |
| `browser.nanobrowser` | `nanobrowser` | `NANOBROWSER` | approval |
| `browser.lightpanda` | `lightpanda` | `LIGHTPANDA` | approval |
| `browser.steel` | `steel-browser` | `STEEL` | approval |
| `browser.playwright_headless` | `playwright` | `PLAYWRIGHT` | approval |
| `screen.sharex` | `ShareX` | `SHAREX` | approval |
| `screen.flameshot` | `flameshot` | `FLAMESHOT` | approval |
| `screen.grim` | `grim` | `GRIM` | approval |
| `screen.scrot` | `scrot` | `SCROT` | approval |
| `screen.maim` | `maim` | `MAIM` | approval |
| `screen.shot_scraper` | `shot-scraper` | `SHOT_SCRAPER` | approval |
| `screen.playwright` | `playwright` | `PLAYWRIGHT_SHOT` | approval |
| `screen.xcap` | `xcap` | `XCAP` | approval |

Flameshot, ShareX, shot-scraper, Playwright, grim, scrot, maim and xcap can save files. Check ShareX post-capture tasks for uploads. Even without arguments scrot may create an output file. Confirm the intended destination before approving a capture.

ShareX, Windows-MCP and Nexus are Windows-oriented; grim expects a Linux
Wayland session, scrot and maim X11. Other programs have their own platform,
display, permission and service requirements. Playwright entries need their
respective CLI and browser binaries; two Playwright overrides are distinct.
The README contains setup guidance, but installing dependencies requires
separate authorization and is not a wrapper action.

### Per-tool dependency and platform detail

The executable column above applies to each tool. The module does not pin or
verify those upstream executables, their runtimes, service endpoints, browser
binaries or platform support; the qualifications below describe the
requirements evidenced by the wrapper, not proof of installation.

| Tools | Additional dependency / platform caveat |
|---|---|
| `hands.cua`, `hands.opendive`, `hands.agent_s` | Respective desktop-control program and compatible host/session; check upstream OS, permissions and runtime separately. |
| `hands.windows_mcp`, `hands.nexus` | Respective Windows UI program and compatible Windows session; Windows orientation does not imply Linux support. |
| `browser.playwright_mcp` | `playwright-mcp` and its browser setup; README identifies `@playwright/mcp`; availability and browser binaries are separate. |
| `browser.devtools_mcp` | `chrome-devtools-mcp` and compatible browser/debugging environment; host platform and remote access depend on upstream. |
| `browser.aside`, `browser.browser_use`, `browser.stagehand`, `browser.skyvern`, `browser.nanobrowser` | Each named program and its own browser/runtime or service environment; wrapper catalog does not establish a CLI installation or OS compatibility. |
| `browser.lightpanda`, `browser.steel` | Respective headless browser executable/service and upstream host/runtime support; no bundled server is provided. |
| `browser.playwright_headless` | `playwright` CLI and installed browser binaries; headless operation still depends on host libraries and upstream platform support. |
| `screen.sharex` | `ShareX`, Windows-oriented, and an accessible capture session. |
| `screen.flameshot` | `flameshot` and supported graphical capture session; verify actual OS/session support upstream. |
| `screen.grim` | `grim`, Linux Wayland and compositor permission. |
| `screen.scrot`, `screen.maim` | Respective executable, Linux X11 display and capture permission. |
| `screen.shot_scraper` | `shot-scraper` and its own web browser/runtime; URLs and output paths can cause network and file effects. |
| `screen.playwright` | `playwright` CLI plus browser binaries; uses `JOONS_HANDS_PLAYWRIGHT_SHOT_CMD`, falling back to `JOONS_HANDS_PLAYWRIGHT_CMD` and then `playwright` when empty or unset. |
| `screen.xcap` | An executable named `xcap` and compatible capture environment; the wrapper does not establish that an upstream library supplies a CLI. Capture is approval-gated like the other screen tools. |

## Calls, results and safe paths

Start `joons-hands serve` as an MCP stdio server; protocol output uses stdout
and tracing uses stderr. In an isolated synthetic check set
`JOONS_CONTRACT_PROBE=1` in that server's environment and call
`hands.programs` with `{}`. The structured `probe: true` result means no
external program was run. This applies only to read-only MCP calls, not CLI
`run` or approval-class tools, and does not prove a display or executable
works.

For an explicitly approved real invocation, CLI syntax is
`joons-hands run hands.cua --confirm -- <program-arguments>`; angle-bracket
text is a placeholder, not an executable example. MCP uses the tool name
`hands.cua` with `{"args":[],"confirm":true}` only after approval;
actual args must match the external program and the authorized task. Avoid
running this illustrative call against a real desktop. For future screenshot
testing use a deliberately synthetic blank session and an agreed disposable
output path, never a user's live screen; capture can still write a file.

The structured result contains `schema_version`, `tool`, `program`, `command`,
`args`, `exit_code`, `stdout`, `stderr` and `truncated`. `command` is the
default program name, not a configured filesystem path. Each stream is limited
to 32,768 characters. Any nonzero exit reports `ok=false`,
`error_code=EXIT_NONZERO` and an MCP error. A missing or unusable program
returns a structured MCP error with `error_code=NOT_CONFIGURED`, the matching
`reason_code` from `hands.programs`, and the original message. Output is
decoded with lossy UTF-8, so binary output is not preserved. A child nonzero
exit is returned in the result rather than necessarily making the wrapper CLI
fail; inspect `exit_code`. The wrapper waits up to 120 seconds for the child
to exit, then returns `TIMEOUT`. stdin is closed: servers that expect
interactive stdin still need a finite command.

### Concrete synthetic inputs and response excerpts

These examples describe source behavior, not results observed on a desktop.

* MCP `hands.programs` with arguments `{}` and server environment
  `JOONS_CONTRACT_PROBE=1` returns structured
  `{"ok":true,"probe":true,"tool":"hands.programs","note":"isolated contract probe; no live program executed"}`.
  It cannot establish that a wrapper executable exists. See `probe_response` in
  [`src/mcp.rs`](src/mcp.rs).
* MCP `hands.cua` with `{"args":[]}` and no confirmation produces an
  invalid-parameters error containing `APPROVAL_REQUIRED`; the upstream
  process is not started. `mutating_tool_requires_approval` checks this
  boundary in [`src/tools.rs`](src/tools.rs).
* For a controlled fake executable configured as
  `JOONS_HANDS_GRIM_CMD` that exits zero and prints `fixture`, a hypothetical
  result excerpt for an approved `screen.grim` call and empty args is
  `{"schema_version":1,"tool":"screen.grim","program":"grim","command":"grim","args":[],"exit_code":0,"ok":true,"stdout":"fixture","stderr":""}`.
  Output and exit code depend on the fake program. A nonzero fake exit
  returns `ok=false` and `error_code=EXIT_NONZERO`. Such a fixture proves
  argument/response plumbing only, not capture. Do not create or execute the
  fake as part of reading this guide.
* The existing `missing_program_errors_by_name` unit test overrides the
  ShareX command with a deliberately nonexistent program and expects a
  named missing-program error. It is an error-path fixture, not a screenshot.

### Worked diagnosis → repair → verification

The following are proposed future procedures, not actions already performed.

1. **Missing executable.** Diagnosis: a `screen.sharex` call reports
   `ShareX is not installed or not on PATH` and names
   `JOONS_HANDS_SHAREX_CMD`. Check host OS, service account PATH and the
   override without capturing a screen. Repair: an authorized maintainer
   corrects the path to the intended compatible executable; obtain separate
   approval before installing anything. Verification: use an approved fake
   executable fixture for wrapper spawn/argv behavior and inspect the
   redacted result; the MCP probe validates only contract wiring. A genuine
   capture requires an approved synthetic session and separate verification.
2. **Executable launches but capture fails.** Diagnosis: `screen.grim`
   returns a nonzero child `exit_code` and display-related stderr; check
   whether the execution session is Linux Wayland and the compositor grants
   capture access, rather than assuming the wrapper failed. Repair: an
   authorized operator selects an appropriate existing session and compatible
   tool; do not change permissions or switch to a real user session without
   approval. Verification: in an explicitly authorized synthetic session,
   capture to a disposable agreed path and check child exit and artifact;
   avoid retaining screen contents. Probe success alone is not evidence.
3. **Approval error.** Diagnosis: `hands.cua` without `confirm` fails before
   process launch. Repair: obtain specific consent and review intended
   arguments; do not use `confirm` just to silence an error. Verification:
   exercise the guard with a synthetic mocked process and separately review
   the approved task; an actual desktop action is outside this check.

## Diagnosis, consent and privacy

`APPROVAL_REQUIRED` means stop and obtain task-specific user approval;
unknown tool and approval map to MCP invalid parameters. A missing or
unusable executable returns a structured MCP error (`isError: true`) with
`NOT_CONFIGURED` and the original message. Other spawn errors map to MCP
internal errors.
First check the exact execution host, catalog entry, PATH or override, then
the child exit and redacted stderr. A missing browser binary, unavailable
display or denied capture permission can be an upstream error even when the
wrapper executable is present. Do not assume a GUI session on a headless
server or infer successful operation from catalog listing.

Read-only annotations do not enforce read-only arguments: an external CLI may
write files, access a website or expose screen contents. Review all arguments,
destinations and user authorization. Screenshots, browser sessions, stdout,
stderr and process arguments may contain credentials or personal material;
do not store or share them without permission. `confirm` is a caller-supplied
flag, not an identity or policy system.

## Change, upgrade and rollback

On an authorized isolated branch preserve schemas and fixtures; review any
incompatible wire change under a new `schema_version`. Follow
[AGENTS](AGENTS.md): targeted failing tests including missing program and
approval, `cargo fmt --all --check`, `cargo clippy --all-targets -- -D
warnings`, `cargo test --locked`, `cargo build --release --locked`, and
`python3 tests/contracts.py`. The README also gives the module contract check.
The contributor guide's `tests/contracts.py` path is absent in this checkout;
report the discrepancy and ask the maintainer for the intended check instead
of claiming it passed or substituting another repository's script.
Probe-only success does not verify a real screen or browser; a deployed MCP
call needs separate authorization. Record actual revision, OS, results and
unverified scopes.

For an approved upgrade, capture the known-good wrapper revision, OS,
executable paths, external tool and browser versions, and configuration
without sensitive contents. Compare catalog and isolated contracts before
any authorized synthetic live check. On regression stop automation and
restore the prior verified wrapper and compatible dependencies/configuration
through the approved deployment process; retest without touching a real
session first. Restoring a binary does not undo browser submissions, desktop
actions or files already written. Only maintainers publish releases.

## GitHub-only handoff

For an authorized future change, use the repository's GitHub source browser:

1. Locate the failing symbol in [`src/tools.rs`](src/tools.rs) (`PROGRAMS`
   or `run`) or [`src/mcp.rs`](src/mcp.rs) (`schema` or
   `HandsServer::call_tool`); compare [`hands.contract.json`](hands.contract.json)
   and the relevant approval and missing-program tests.
2. Edit on a new branch or fork and open a pull request only with publication
   approval. Inspect the whole PR diff, arguments, approval classification and
   contract, and the checks GitHub actually reports; missing checks are not
   passes. Do not add workflows contrary to [AGENTS](AGENTS.md).
3. Attach an approved sanitized reproduction using fake executable arguments
   and output, expected and actual results, revision and platform. Remove real
   screenshots, URLs, session data, paths and secrets; note the absent
   `tests/contracts.py`.
4. Hand native Windows/Linux checks, synthetic-session capture or browser
   validation, release and deployment to an authorized maintainer; a
   browser-only source review cannot establish those outcomes. Report any
   unavailable checks explicitly.
5. If a merged change needs reverting, obtain approval and use a reviewed
   revert PR for the specific change; verify its diff and available checks,
   then have the maintainer verify the restored native binary in an authorized
   synthetic session. A source revert cannot undo previous desktop actions or
   files written.
