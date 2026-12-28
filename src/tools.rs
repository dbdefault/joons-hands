use serde_json::{Value, json};
use std::process::Stdio;
use thiserror::Error;
use tokio::io::AsyncReadExt;
use tokio::process::Command;

#[derive(Debug, Error)]
pub enum HandsError {
    #[error("APPROVAL_REQUIRED: {0} changes state; pass confirm=true after user approval")]
    ApprovalRequired(String),
    #[error(
        "{0} is not installed or not on PATH (set {1} to its path). Check hands.programs on the same PC."
    )]
    NotInstalled(String, String),
    #[error(
        "{0} is installed but not usable (set {1} to a usable path). Check hands.programs on the same PC."
    )]
    Unusable(String, String),
    #[error("{0} did not exit within {1} ms")]
    Timeout(String, u64),
    #[error("unknown tool: {0}")]
    UnknownTool(String),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}

impl HandsError {
    pub fn error_code(&self) -> Option<&'static str> {
        match self {
            Self::NotInstalled(_, _) | Self::Unusable(_, _) => Some("NOT_CONFIGURED"),
            Self::Timeout(_, _) => Some("TIMEOUT"),
            _ => None,
        }
    }

    pub fn reason_code(&self) -> Option<&'static str> {
        match self {
            Self::NotInstalled(_, _) => Some("EXECUTABLE_NOT_FOUND"),
            Self::Unusable(_, _) => Some("EXECUTABLE_UNUSABLE"),
            Self::Timeout(_, _) => Some("PROCESS_TIMEOUT"),
            _ => None,
        }
    }

    pub fn structured_failure(&self, tool: &str, program: &str) -> Option<Value> {
        let error_code = self.error_code()?;
        Some(json!({
            "schema_version": crate::SCHEMA_VERSION,
            "tool": tool,
            "program": program,
            "ok": false,
            "status": "failed",
            "error_code": error_code,
            "reason_code": self.reason_code(),
            "message": self.to_string(),
        }))
    }
}

pub struct Program {
    pub tool: &'static str,
    pub name: &'static str,
    pub command: &'static str,
    pub env_key: &'static str,
    pub description: &'static str,
    pub read_only: bool,
}

pub const PROGRAMS: &[Program] = &[
    Program {
        tool: "hands.cua",
        name: "Cua",
        command: "cua",
        env_key: "JOONS_HANDS_CUA_CMD",
        description: "Computer control in the background without taking cursor or focus (Cua driver). Requires Cua on the selected PC; call hands.programs first.",
        read_only: false,
    },
    Program {
        tool: "hands.opendive",
        name: "OpenDive",
        command: "opendive",
        env_key: "JOONS_HANDS_OPENDIVE_CMD",
        description: "Desktop control agent OpenDive (Skydive-style, MCP capable). Requires OpenDive on the selected PC; call hands.programs first.",
        read_only: false,
    },
    Program {
        tool: "hands.agent_s",
        name: "Agent-S",
        command: "agent-s",
        env_key: "JOONS_HANDS_AGENT_S_CMD",
        description: "Desktop GUI agent Agent-S. Requires Agent-S on the selected PC; call hands.programs first.",
        read_only: false,
    },
    Program {
        tool: "hands.windows_mcp",
        name: "Windows-MCP",
        command: "windows-mcp",
        env_key: "JOONS_HANDS_WINDOWS_MCP_CMD",
        description: "Windows UI automation via Windows-MCP. Windows hosts only. Call hands.programs on the same PC first.",
        read_only: false,
    },
    Program {
        tool: "hands.nexus",
        name: "NexusWindows",
        command: "nexus-windows",
        env_key: "JOONS_HANDS_NEXUS_CMD",
        description: "Windows UI automation via NexusWindows. Windows hosts only. This program may ignore --help and print an MCP tool list; a nonzero exit is an error. Call hands.programs on the same PC first.",
        read_only: false,
    },
    Program {
        tool: "browser.playwright_mcp",
        name: "Playwright MCP",
        command: "playwright-mcp",
        env_key: "JOONS_HANDS_PLAYWRIGHT_MCP_CMD",
        description: "Browser control via Microsoft Playwright MCP (playwright-mcp program; requires @playwright/mcp installed, set JOONS_HANDS_PLAYWRIGHT_MCP_CMD if not on PATH). Call hands.programs on the same PC first.",
        read_only: false,
    },
    Program {
        tool: "browser.devtools_mcp",
        name: "Chrome DevTools MCP",
        command: "chrome-devtools-mcp",
        env_key: "JOONS_HANDS_DEVTOOLS_MCP_CMD",
        description: "Browser debugging via Chrome DevTools MCP. Requires chrome-devtools-mcp on the selected PC; call hands.programs first.",
        read_only: false,
    },
    Program {
        tool: "browser.aside",
        name: "Aside",
        command: "aside",
        env_key: "JOONS_HANDS_ASIDE_CMD",
        description: "Browser control via Aside. Use `repl` for direct control. Plain text defaults to delegated `exec`. The 120s remote budget includes setup and teardown as well as REPL execution. The PC running the Aside CLI may differ from the browser host Aside controls.",
        read_only: false,
    },
    Program {
        tool: "browser.browser_use",
        name: "Browser Use",
        command: "browser-use",
        env_key: "JOONS_HANDS_BROWSER_USE_CMD",
        description: "Goal-driven browser agent Browser Use. Requires browser-use on the selected PC; call hands.programs first.",
        read_only: false,
    },
    Program {
        tool: "browser.stagehand",
        name: "Stagehand",
        command: "stagehand",
        env_key: "JOONS_HANDS_STAGEHAND_CMD",
        description: "Browser automation SDK Stagehand (act/observe/extract). Requires stagehand on the selected PC; call hands.programs first.",
        read_only: false,
    },
    Program {
        tool: "browser.skyvern",
        name: "Skyvern",
        command: "skyvern",
        env_key: "JOONS_HANDS_SKYVERN_CMD",
        description: "Vision+DOM browser RPA Skyvern for forms and portals. Requires skyvern on the selected PC; call hands.programs first.",
        read_only: false,
    },
    Program {
        tool: "browser.nanobrowser",
        name: "Nanobrowser",
        command: "nanobrowser",
        env_key: "JOONS_HANDS_NANOBROWSER_CMD",
        description: "In-Chrome agent Nanobrowser. Requires nanobrowser on the selected PC; call hands.programs first.",
        read_only: false,
    },
    Program {
        tool: "browser.lightpanda",
        name: "Lightpanda",
        command: "lightpanda",
        env_key: "JOONS_HANDS_LIGHTPANDA_CMD",
        description: "Lightpanda runs one command and waits for exit. Use fetch for page output. A long-running serve command cannot return a reusable CDP session through this tool. Requires lightpanda on the selected PC; call hands.programs first.",
        read_only: false,
    },
    Program {
        tool: "browser.steel",
        name: "Steel Browser",
        command: "steel-browser",
        env_key: "JOONS_HANDS_STEEL_CMD",
        description: "Self-hosted headless browser API Steel Browser. Requires steel-browser on the selected PC; call hands.programs first.",
        read_only: false,
    },
    Program {
        tool: "browser.playwright_headless",
        name: "Playwright (headless)",
        command: "playwright",
        env_key: "JOONS_HANDS_PLAYWRIGHT_CMD",
        description: "Headless Playwright CLI (playwright program; requires playwright installed plus browsers via playwright install).",
        read_only: false,
    },
    Program {
        tool: "screen.sharex",
        name: "ShareX",
        command: "ShareX",
        env_key: "JOONS_HANDS_SHAREX_CMD",
        description: "ShareX can save or share a screenshot using configured tasks. Windows GUI program; --help may not print console help and the call times out if the process does not exit. Confirm the destination and obtain approval.",
        read_only: false,
    },
    Program {
        tool: "screen.flameshot",
        name: "Flameshot",
        command: "flameshot",
        env_key: "JOONS_HANDS_FLAMESHOT_CMD",
        description: "Flameshot can save a screenshot. Confirm the destination and obtain approval. Call hands.programs on the same PC first.",
        read_only: false,
    },
    Program {
        tool: "screen.grim",
        name: "grim",
        command: "grim",
        env_key: "JOONS_HANDS_GRIM_CMD",
        description: "Screenshot with grim (Linux Wayland). May save a file. Check the destination and obtain approval. Call hands.programs on the same PC first.",
        read_only: false,
    },
    Program {
        tool: "screen.scrot",
        name: "scrot",
        command: "scrot",
        env_key: "JOONS_HANDS_SCROT_CMD",
        description: "Screenshot with scrot (Linux X11). May save a file. Check the destination and obtain approval. Call hands.programs on the same PC first.",
        read_only: false,
    },
    Program {
        tool: "screen.maim",
        name: "maim",
        command: "maim",
        env_key: "JOONS_HANDS_MAIM_CMD",
        description: "Screenshot with maim (Linux X11). May save a file. Check the destination and obtain approval. Call hands.programs on the same PC first.",
        read_only: false,
    },
    Program {
        tool: "screen.shot_scraper",
        name: "shot-scraper",
        command: "shot-scraper",
        env_key: "JOONS_HANDS_SHOT_SCRAPER_CMD",
        description: "shot-scraper can save a page screenshot. Confirm the output path and obtain approval.",
        read_only: false,
    },
    Program {
        tool: "screen.playwright",
        name: "Playwright screenshot",
        command: "playwright",
        env_key: "JOONS_HANDS_PLAYWRIGHT_SHOT_CMD",
        description: "Playwright CLI with installed browsers. Pass [\"screenshot\", \"<url>\", \"<out.png>\"] as separate arguments. Check the output path and obtain approval before saving.",
        read_only: false,
    },
    Program {
        tool: "screen.xcap",
        name: "xcap",
        command: "xcap",
        env_key: "JOONS_HANDS_XCAP_CMD",
        description: "Screen capture with an external xcap executable (upstream xcap crate is library-only; requires a separate CLI or JOONS_HANDS_XCAP_CMD). May save a file. Check the destination and obtain approval. Call hands.programs on the same PC first.",
        read_only: false,
    },
];

pub fn program(tool: &str) -> Option<&'static Program> {
    PROGRAMS.iter().find(|p| p.tool == tool)
}

const MAX_OUTPUT_CHARS: usize = 32_768;
const DEFAULT_TIMEOUT_MS: u64 = 120_000;

fn run_timeout() -> std::time::Duration {
    let ms = std::env::var("JOONS_HANDS_TIMEOUT_MS")
        .ok()
        .and_then(|value| value.parse::<u64>().ok())
        .filter(|value| *value > 0)
        .unwrap_or(DEFAULT_TIMEOUT_MS);
    std::time::Duration::from_millis(ms)
}

fn mark_failed(payload: &mut Value, error_code: &str) {
    payload["ok"] = json!(false);
    payload["status"] = json!("failed");
    payload["error_code"] = json!(error_code);
}

async fn capture(mut stream: impl tokio::io::AsyncRead + Unpin) -> std::io::Result<(String, bool)> {
    // A Unicode scalar takes at most four bytes. Keep an overflow byte and
    // drain the rest so a verbose process cannot block on a full pipe.
    let mut bytes = Vec::new();
    (&mut stream)
        .take((MAX_OUTPUT_CHARS * 4 + 1) as u64)
        .read_to_end(&mut bytes)
        .await?;
    tokio::io::copy(&mut stream, &mut tokio::io::sink()).await?;
    Ok(bytes_to_capped_string(bytes))
}

fn bytes_to_capped_string(bytes: Vec<u8>) -> (String, bool) {
    let mut text = String::from_utf8(bytes)
        .unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned());
    if let Some((idx, _)) = text.char_indices().nth(MAX_OUTPUT_CHARS) {
        text.truncate(idx);
        (text, true)
    } else {
        (text, false)
    }
}

pub async fn run(tool: &str, args: &[String], confirm: bool) -> Result<Value, HandsError> {
    let p = program(tool).ok_or_else(|| HandsError::UnknownTool(tool.to_string()))?;
    if !p.read_only && !confirm {
        return Err(HandsError::ApprovalRequired(p.name.to_string()));
    }
    match crate::programs::launcher_status(p) {
        crate::programs::LauncherStatus::Missing => {
            return Err(HandsError::NotInstalled(
                p.name.to_string(),
                p.env_key.to_string(),
            ));
        }
        crate::programs::LauncherStatus::Unusable => {
            return Err(HandsError::Unusable(
                p.name.to_string(),
                p.env_key.to_string(),
            ));
        }
        crate::programs::LauncherStatus::Found => {}
    }
    let (command, _) = crate::programs::command(p);
    let mut child = Command::new(&command)
        .args(args)
        .stdin(Stdio::null())
        .kill_on_drop(true)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| match e.kind() {
            std::io::ErrorKind::NotFound => {
                HandsError::NotInstalled(p.name.to_string(), p.env_key.to_string())
            }
            std::io::ErrorKind::PermissionDenied => {
                HandsError::Unusable(p.name.to_string(), p.env_key.to_string())
            }
            _ => HandsError::Io(e),
        })?;
    let out = child.stdout.take().expect("piped stdout");
    let err = child.stderr.take().expect("piped stderr");
    let timeout = run_timeout();
    let waited = tokio::time::timeout(timeout, async {
        tokio::try_join!(child.wait(), capture(out), capture(err))
    })
    .await;
    let (status, (stdout, out_trunc), (stderr, err_trunc)) = match waited {
        Ok(result) => result?,
        Err(_) => {
            let _ = child.kill().await;
            let _ = child.wait().await;
            return Err(HandsError::Timeout(
                p.name.to_string(),
                timeout.as_millis() as u64,
            ));
        }
    };
    let exit_code = status.code();
    let mut payload = json!({
        "schema_version": crate::SCHEMA_VERSION,
        "tool": p.tool,
        "program": p.name,
        "command": p.command,
        "args": args,
        "exit_code": exit_code,
        "stdout": stdout,
        "stderr": stderr,
        "truncated": out_trunc || err_trunc,
    });
    // Preserve the raw exit_code. Any nonzero wrapper exit is an honest MCP
    // failure so gateways do not record the call as ok.
    if !status.success() {
        mark_failed(&mut payload, "EXIT_NONZERO");
        if let Some(code) = exit_code {
            payload["message"] = json!(format!("{} exited with code {code}", p.name));
        } else {
            payload["message"] = json!(format!("{} terminated without an exit code", p.name));
        }
    } else {
        payload["ok"] = json!(true);
    }
    Ok(payload)
}

#[cfg(test)]
mod tests {
    use super::*;

    static ENV_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

    #[test]
    fn catalog_covers_all_programs() {
        assert_eq!(PROGRAMS.len(), 23);
        assert!(program("hands.cua").is_some());
        assert!(program("screen.sharex").is_some());
    }

    #[test]
    fn lightpanda_documents_one_shot_execution() {
        let tool = program("browser.lightpanda").unwrap();
        assert!(!tool.read_only);
        for hint in [
            "fetch",
            "waits for exit",
            "serve",
            "reusable CDP",
            "hands.programs",
        ] {
            assert!(tool.description.contains(hint), "{hint}");
        }
    }

    #[test]
    fn xcap_is_approval_gated_like_other_screen_tools() {
        let tool = program("screen.xcap").unwrap();
        assert!(!tool.read_only);
        assert!(tool.description.contains("approval"));
        assert!(tool.description.contains("hands.programs"));
    }

    #[tokio::test]
    async fn mutating_tool_requires_approval() {
        for tool in [
            "screen.flameshot",
            "screen.sharex",
            "screen.shot_scraper",
            "screen.grim",
            "screen.maim",
            "screen.scrot",
            "screen.playwright",
            "screen.xcap",
        ] {
            assert!(!program(tool).unwrap().read_only);
            let err = run(tool, &[], false).await.unwrap_err();
            assert!(err.to_string().contains("APPROVAL_REQUIRED"));
        }
        let err = run("hands.cua", &[], false).await.unwrap_err();
        assert!(err.to_string().contains("APPROVAL_REQUIRED"));
    }

    #[tokio::test]
    async fn drains_both_short_and_oversized_text() {
        for (count, clipped) in [
            (4, false),
            (MAX_OUTPUT_CHARS, false),
            (MAX_OUTPUT_CHARS + 8, true),
        ] {
            let text = "🌐".repeat(count);
            let mut input = text.as_bytes();
            let (out, truncated) = capture(&mut input).await.unwrap();
            assert!(input.is_empty());
            assert_eq!(out, &text[..count.min(MAX_OUTPUT_CHARS) * 4]);
            assert_eq!(truncated, clipped);
        }
        let (out, truncated) = capture(&b"abc\xff"[..]).await.unwrap();
        assert_eq!(out, "abc�");
        assert!(!truncated);
    }

    #[tokio::test]
    async fn missing_program_errors_by_name() {
        let _guard = ENV_LOCK.lock().await;
        unsafe { std::env::set_var("JOONS_HANDS_SHAREX_CMD", "joons-hands-no-such-program-xyz") };
        let err = run("screen.sharex", &[], true).await.unwrap_err();
        assert!(err.to_string().contains("ShareX"));
        assert_eq!(err.error_code(), Some("NOT_CONFIGURED"));
        assert_eq!(err.reason_code(), Some("EXECUTABLE_NOT_FOUND"));
        let payload = err.structured_failure("screen.sharex", "ShareX").unwrap();
        assert_eq!(payload["ok"], false);
        assert!(payload["message"].as_str().unwrap().contains("ShareX"));
        unsafe { std::env::remove_var("JOONS_HANDS_SHAREX_CMD") };
    }

    #[cfg(unix)]
    fn write_stub(dir: &std::path::Path, name: &str, body: &str) -> std::path::PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let path = dir.join(name);
        std::fs::write(&path, body).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        path
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn nonzero_exit_is_marked_failed() {
        let _guard = ENV_LOCK.lock().await;
        let dir = tempfile::tempdir().unwrap();
        let stub = write_stub(
            dir.path(),
            "grim-stub",
            "#!/bin/sh\necho \"grim: invalid option -- '-'\" >&2\nexit 1\n",
        );
        unsafe { std::env::set_var("JOONS_HANDS_GRIM_CMD", &stub) };
        let payload = run("screen.grim", &["--help".into()], true).await.unwrap();
        unsafe { std::env::remove_var("JOONS_HANDS_GRIM_CMD") };
        assert_eq!(payload["exit_code"], 1);
        assert_eq!(payload["ok"], false);
        assert_eq!(payload["error_code"], "EXIT_NONZERO");
        assert_eq!(payload["command"], "grim");
        assert!(
            payload["stderr"]
                .as_str()
                .unwrap()
                .contains("invalid option")
        );
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn oversized_help_output_is_capped() {
        let _guard = ENV_LOCK.lock().await;
        let dir = tempfile::tempdir().unwrap();
        let stub = write_stub(
            dir.path(),
            "nexus-stub",
            "#!/bin/sh\npython3 -c 'print(\"N\"*40000)'\nexit 1\n",
        );
        unsafe { std::env::set_var("JOONS_HANDS_NEXUS_CMD", &stub) };
        let payload = run("hands.nexus", &["--help".into()], true).await.unwrap();
        unsafe { std::env::remove_var("JOONS_HANDS_NEXUS_CMD") };
        assert_eq!(payload["ok"], false);
        assert_eq!(payload["truncated"], true);
        assert_eq!(
            payload["stdout"].as_str().unwrap().chars().count(),
            MAX_OUTPUT_CHARS
        );
        assert_eq!(payload["command"], "nexus-windows");
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn hanging_program_times_out() {
        let _guard = ENV_LOCK.lock().await;
        let dir = tempfile::tempdir().unwrap();
        let stub = write_stub(dir.path(), "sharex-stub", "#!/bin/sh\nsleep 5\n");
        unsafe {
            std::env::set_var("JOONS_HANDS_SHAREX_CMD", &stub);
            std::env::set_var("JOONS_HANDS_TIMEOUT_MS", "200");
        }
        let err = run("screen.sharex", &["--help".into()], true)
            .await
            .unwrap_err();
        unsafe {
            std::env::remove_var("JOONS_HANDS_SHAREX_CMD");
            std::env::remove_var("JOONS_HANDS_TIMEOUT_MS");
        }
        assert_eq!(err.error_code(), Some("TIMEOUT"));
        assert!(err.to_string().contains("did not exit"));
    }
}
