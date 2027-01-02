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
    #[error("INVALID_ARGUMENTS: {0}")]
    InvalidArguments(String),
    #[error("unknown tool: {0}")]
    UnknownTool(String),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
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
        description: "Computer control in the background without taking cursor or focus (Cua driver).",
        read_only: false,
    },
    Program {
        tool: "hands.opendive",
        name: "OpenDive",
        command: "opendive",
        env_key: "JOONS_HANDS_OPENDIVE_CMD",
        description: "Desktop control agent OpenDive (Skydive-style, MCP capable).",
        read_only: false,
    },
    Program {
        tool: "hands.deskdive",
        name: "DeskDive",
        command: "deskdive",
        env_key: "JOONS_HANDS_DESKDIVE_CMD",
        description: "Native Rust Computer Use and desktop control via DeskDive (doctor --json, self-check, events --jsonl, capture, OCR, input, stdio MCP). Physical-input pause and local Confirm gates remain enforced.",
        read_only: false,
    },
    Program {
        tool: "hands.agent_s",
        name: "Agent-S",
        command: "agent-s",
        env_key: "JOONS_HANDS_AGENT_S_CMD",
        description: "Desktop GUI agent Agent-S.",
        read_only: false,
    },
    Program {
        tool: "hands.windows_mcp",
        name: "Windows-MCP",
        command: "windows-mcp",
        env_key: "JOONS_HANDS_WINDOWS_MCP_CMD",
        description: "Windows UI automation via Windows-MCP.",
        read_only: false,
    },
    Program {
        tool: "hands.nexus",
        name: "NexusWindows",
        command: "nexus-windows",
        env_key: "JOONS_HANDS_NEXUS_CMD",
        description: "Windows UI automation via NexusWindows.",
        read_only: false,
    },
    Program {
        tool: "browser.playwright_mcp",
        name: "Playwright MCP",
        command: "playwright-mcp",
        env_key: "JOONS_HANDS_PLAYWRIGHT_MCP_CMD",
        description: "Browser control via Microsoft Playwright MCP (playwright-mcp program; requires @playwright/mcp installed, set JOONS_HANDS_PLAYWRIGHT_MCP_CMD if not on PATH).",
        read_only: false,
    },
    Program {
        tool: "browser.devtools_mcp",
        name: "Chrome DevTools MCP",
        command: "chrome-devtools-mcp",
        env_key: "JOONS_HANDS_DEVTOOLS_MCP_CMD",
        description: "Browser debugging via Chrome DevTools MCP.",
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
        description: "Goal-driven browser agent Browser Use.",
        read_only: false,
    },
    Program {
        tool: "browser.stagehand",
        name: "Stagehand",
        command: "stagehand",
        env_key: "JOONS_HANDS_STAGEHAND_CMD",
        description: "Browser automation SDK Stagehand (act/observe/extract).",
        read_only: false,
    },
    Program {
        tool: "browser.skyvern",
        name: "Skyvern",
        command: "skyvern",
        env_key: "JOONS_HANDS_SKYVERN_CMD",
        description: "Vision+DOM browser RPA Skyvern for forms and portals.",
        read_only: false,
    },
    Program {
        tool: "browser.nanobrowser",
        name: "Nanobrowser",
        command: "nanobrowser",
        env_key: "JOONS_HANDS_NANOBROWSER_CMD",
        description: "In-Chrome agent Nanobrowser.",
        read_only: false,
    },
    Program {
        tool: "browser.lightpanda",
        name: "Lightpanda",
        command: "lightpanda",
        env_key: "JOONS_HANDS_LIGHTPANDA_CMD",
        description: "Lightpanda requires a one-shot command (fetch, --help, version) and waits for exit. Long-running serve is unsupported and cannot return a reusable CDP session.",
        read_only: false,
    },
    Program {
        tool: "browser.steel",
        name: "Steel Browser",
        command: "steel-browser",
        env_key: "JOONS_HANDS_STEEL_CMD",
        description: "Self-hosted headless browser API Steel Browser.",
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
        description: "ShareX can save or share a screenshot using configured tasks. Confirm the destination and obtain approval.",
        read_only: false,
    },
    Program {
        tool: "screen.flameshot",
        name: "Flameshot",
        command: "flameshot",
        env_key: "JOONS_HANDS_FLAMESHOT_CMD",
        description: "Flameshot can save a screenshot. Confirm the destination and obtain approval.",
        read_only: false,
    },
    Program {
        tool: "screen.grim",
        name: "grim",
        command: "grim",
        env_key: "JOONS_HANDS_GRIM_CMD",
        description: "Screenshot with grim (Linux Wayland). May save a file. Check the destination and obtain approval.",
        read_only: false,
    },
    Program {
        tool: "screen.scrot",
        name: "scrot",
        command: "scrot",
        env_key: "JOONS_HANDS_SCROT_CMD",
        description: "Screenshot with scrot (Linux X11). May save a file. Check the destination and obtain approval.",
        read_only: false,
    },
    Program {
        tool: "screen.maim",
        name: "maim",
        command: "maim",
        env_key: "JOONS_HANDS_MAIM_CMD",
        description: "Screenshot with maim (Linux X11). May save a file. Check the destination and obtain approval.",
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
        description: "Screen capture with external xcap executable (upstream xcap crate is library-only; requires separate CLI or JOONS_HANDS_XCAP_CMD).",
        read_only: true,
    },
];

pub fn program(tool: &str) -> Option<&'static Program> {
    PROGRAMS.iter().find(|p| p.tool == tool)
}

const MAX_OUTPUT_CHARS: usize = 200_000;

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

fn validate_args(p: &Program, args: &[String]) -> Result<(), HandsError> {
    if p.tool == "browser.lightpanda"
        && args.first().is_none_or(|arg| {
            let a = arg.trim();
            a == "serve"
                || a == "--port"
                || a == "--host"
                || a.starts_with("--port=")
                || a.starts_with("--host=")
        })
    {
        return Err(HandsError::InvalidArguments(
            "Lightpanda requires a one-shot command (fetch, --help, version); long-running serve is unsupported".into(),
        ));
    }
    if p.tool == "browser.lightpanda"
        && let Some(index) = args.iter().position(|arg| arg.trim().is_empty())
    {
        return Err(HandsError::InvalidArguments(format!(
            "{} argument {index} is empty; pass a lightpanda command such as fetch and a URL",
            p.name
        )));
    }
    Ok(())
}

/// shot-scraper writes progress logs such as `- navigating to ...` before the
/// real exception; surface the error line instead of the progress log.
fn shot_scraper_error_summary(stderr: &str) -> String {
    let lines: Vec<&str> = stderr
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    let is_progress = |line: &&str| {
        line.starts_with("- ") || line.starts_with("Traceback (most recent call last)")
    };
    lines
        .iter()
        .rev()
        .find(|line| !is_progress(line))
        .or_else(|| lines.last())
        .map_or_else(
            || "shot-scraper failed without error output".to_string(),
            |line| (*line).to_string(),
        )
}

pub async fn run(tool: &str, args: &[String], confirm: bool) -> Result<Value, HandsError> {
    let p = program(tool).ok_or_else(|| HandsError::UnknownTool(tool.to_string()))?;
    validate_args(p, args)?;
    if !p.read_only && !confirm {
        return Err(HandsError::ApprovalRequired(p.name.to_string()));
    }
    let (command, _) = crate::programs::command(p);
    let mut cmd = Command::new(&command);
    cmd.args(args)
        .stdin(Stdio::null())
        .kill_on_drop(true)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    cmd.creation_flags(0x0800_0000);
    let mut child = cmd
        .spawn()
        .map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                HandsError::NotInstalled(p.name.to_string(), p.env_key.to_string())
            } else {
                HandsError::Io(e)
            }
        })?;
    let out = child.stdout.take().expect("piped stdout");
    let err = child.stderr.take().expect("piped stderr");
    let (status, (stdout, out_trunc), (stderr, err_trunc)) =
        tokio::try_join!(child.wait(), capture(out), capture(err))?;
    let exit_code = status.code();
    let mut payload = json!({
        "schema_version": crate::SCHEMA_VERSION,
        "tool": p.tool,
        "program": p.name,
        "command": command,
        "args": args,
        "exit_code": exit_code,
        "stdout": stdout,
        "stderr": stderr,
        "truncated": out_trunc || err_trunc,
    });
    // Preserve raw exit_code, stdout, and stderr; mark any non-zero or signaled exit
    // as failed so MCP gateways surface it as an error instead of silent success.
    if !status.success() {
        payload["ok"] = json!(false);
        payload["status"] = json!("failed");
        if p.tool == "screen.shot_scraper" {
            let summary = shot_scraper_error_summary(&stderr);
            payload["error_code"] = json!("NON_ZERO_EXIT");
            payload["reason_code"] = json!("NON_ZERO_EXIT");
            payload["error_summary"] = json!(summary);
            payload["message"] = json!(summary);
        } else {
            payload["error_code"] = json!(if exit_code.is_some() {
                "EXIT_NONZERO"
            } else {
                "EXIT_SIGNAL"
            });
        }
    }
    Ok(payload)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_covers_all_programs() {
        assert_eq!(PROGRAMS.len(), 24);
        assert!(program("hands.cua").is_some());
        assert!(program("hands.deskdive").is_some());
        assert!(program("screen.sharex").is_some());
    }

    #[test]
    fn lightpanda_documents_one_shot_execution() {
        let tool = program("browser.lightpanda").unwrap();
        assert!(!tool.read_only);
        for hint in ["fetch", "waits for exit", "serve", "reusable CDP"] {
            assert!(tool.description.contains(hint), "{hint}");
        }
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
        ] {
            assert!(!program(tool).unwrap().read_only);
            let err = run(tool, &[], false).await.unwrap_err();
            assert!(err.to_string().contains("APPROVAL_REQUIRED"));
        }
        let err = run("hands.cua", &[], false).await.unwrap_err();
        assert!(err.to_string().contains("APPROVAL_REQUIRED"));
        let err = run("hands.deskdive", &["doctor".into(), "--json".into()], false)
            .await
            .unwrap_err();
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
        unsafe { std::env::set_var("JOONS_HANDS_SHAREX_CMD", "joons-hands-no-such-program-xyz") };
        let err = run("screen.sharex", &[], true).await.unwrap_err();
        assert!(err.to_string().contains("ShareX"));
    }

    #[test]
    fn shot_scraper_summary_skips_progress_lines() {
        let stderr = concat!(
            "- navigating to \"http://zzqq-nonexistent.invalid/\", waiting until \"load\"\n",
            "Traceback (most recent call last):\n",
            "  File \"shot_scraper/cli.py\", line 123, in shot\n",
            "playwright._impl._errors.Error: net::ERR_NAME_NOT_RESOLVED at http://zzqq-nonexistent.invalid/\n"
        );
        let summary = shot_scraper_error_summary(stderr);
        assert!(summary.contains("net::ERR_NAME_NOT_RESOLVED"), "{summary}");
        assert!(!summary.contains("- navigating to"), "{summary}");
        assert_eq!(
            shot_scraper_error_summary("- navigating to \"http://x.invalid/\""),
            "- navigating to \"http://x.invalid/\""
        );
        assert_eq!(
            shot_scraper_error_summary(""),
            "shot-scraper failed without error output"
        );
    }

    #[tokio::test]
    async fn lightpanda_rejects_empty_arguments_before_launch() {
        for args in [
            vec![],
            vec!["".into()],
            vec!["   ".into()],
            vec!["serve".into()],
        ] {
            let err = run("browser.lightpanda", &args, false).await.unwrap_err();
            assert!(matches!(err, HandsError::InvalidArguments(_)));
            assert!(err.to_string().starts_with("INVALID_ARGUMENTS:"));
        }
    }
}
