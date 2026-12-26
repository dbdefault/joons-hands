use serde_json::{Value, json};
use std::process::Stdio;
use thiserror::Error;
use tokio::process::Command;

#[derive(Debug, Error)]
pub enum HandsError {
    #[error("APPROVAL_REQUIRED: {0} changes state; pass confirm=true after user approval")]
    ApprovalRequired(String),
    #[error("{0} is not installed or not on PATH (set {1} to its path)")]
    NotInstalled(String, String),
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
        description: "Browser control via Aside.",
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
        description: "Headless server browser Lightpanda (CDP compatible).",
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
        description: "Screenshot with ShareX (Windows).",
        read_only: true,
    },
    Program {
        tool: "screen.flameshot",
        name: "Flameshot",
        command: "flameshot",
        env_key: "JOONS_HANDS_FLAMESHOT_CMD",
        description: "Screenshot with Flameshot.",
        read_only: true,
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
        description: "Web page screenshot with shot-scraper.",
        read_only: true,
    },
    Program {
        tool: "screen.playwright",
        name: "Playwright screenshot",
        command: "playwright",
        env_key: "JOONS_HANDS_PLAYWRIGHT_SHOT_CMD",
        description: "Web page screenshot with Playwright CLI (requires playwright installed plus browsers via playwright install).",
        read_only: true,
    },
    Program {
        tool: "screen.xcap",
        name: "xcap",
        command: "xcap",
        env_key: "JOONS_HANDS_XCAP_CMD",
        description: "Screen capture with xcap.",
        read_only: true,
    },
];

pub fn program(tool: &str) -> Option<&'static Program> {
    PROGRAMS.iter().find(|p| p.tool == tool)
}

/// Run one pure program as-is. Arguments are passed one by one,
/// never joined into a shell string. Output is returned unchanged.
pub async fn run(tool: &str, args: &[String], confirm: bool) -> Result<Value, HandsError> {
    let p = program(tool).ok_or_else(|| HandsError::UnknownTool(tool.to_string()))?;
    if !p.read_only && !confirm {
        return Err(HandsError::ApprovalRequired(p.name.to_string()));
    }
    let command = std::env::var(p.env_key).unwrap_or_else(|_| p.command.to_string());
    let output = Command::new(&command)
        .args(args)
        .stdin(Stdio::null())
        .output()
        .await
        .map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                HandsError::NotInstalled(p.name.to_string(), p.env_key.to_string())
            } else {
                HandsError::Io(e)
            }
        })?;
    Ok(json!({
        "schema_version": crate::SCHEMA_VERSION,
        "tool": p.tool,
        "program": p.name,
        "command": command,
        "args": args,
        "exit_code": output.status.code(),
        "stdout": String::from_utf8_lossy(&output.stdout),
        "stderr": String::from_utf8_lossy(&output.stderr),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_covers_all_programs() {
        assert_eq!(PROGRAMS.len(), 23);
        assert!(program("hands.cua").is_some());
        assert!(program("screen.sharex").is_some());
    }

    #[tokio::test]
    async fn mutating_tool_requires_approval() {
        for tool in ["screen.grim", "screen.maim", "screen.scrot"] {
            assert!(!program(tool).unwrap().read_only);
            let err = run(tool, &[], false).await.unwrap_err();
            assert!(err.to_string().contains("APPROVAL_REQUIRED"));
        }
        let err = run("hands.cua", &[], false).await.unwrap_err();
        assert!(err.to_string().contains("APPROVAL_REQUIRED"));
    }

    #[tokio::test]
    async fn missing_program_errors_by_name() {
        unsafe { std::env::set_var("JOONS_HANDS_SHAREX_CMD", "joons-hands-no-such-program-xyz") };
        let err = run("screen.sharex", &[], false).await.unwrap_err();
        assert!(err.to_string().contains("ShareX"));
    }
}
