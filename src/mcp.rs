use std::sync::Arc;

use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, ErrorData, Implementation,
    ListToolsResult, PaginatedRequestParams, ServerCapabilities, ServerConfig, Tool,
    ToolAnnotations,
};
use rmcp::service::{RequestContext, RoleServer};
use rmcp::{ServerHandler, ServiceExt, transport::stdio};
use serde_json::{Map, Value, json};

use crate::tools::{self, HandsError, PROGRAMS};
use crate::{MODULE, REVISION};

fn schema() -> Arc<Map<String, Value>> {
    let value = json!({
        "type": "object",
        "properties": {
            "args": {"type": "array", "items": {"type": "string"}, "description": "Arguments passed to the pure program, one by one"},
            "confirm": {"type": "boolean", "description": "User approval for state-changing tools"}
        },
        "additionalProperties": false,
    });
    Arc::new(value.as_object().unwrap().clone())
}

fn probe_response(tool: &str) -> Option<Value> {
    // Isolated contract probe: never touch live programs or files.
    if std::env::var("JOONS_CONTRACT_PROBE").as_deref() == Ok("1") {
        Some(json!({"ok": true, "probe": true, "tool": tool,
            "note": "isolated contract probe; no live program executed"}))
    } else {
        None
    }
}

fn annotations(read_only: bool) -> ToolAnnotations {
    ToolAnnotations::new()
        .read_only(read_only)
        .destructive(!read_only)
        .idempotent(read_only)
        .open_world(true)
}

#[derive(serde::Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
struct CallArgs {
    args: Vec<String>,
    confirm: bool,
}

struct HandsServer;

impl HandsServer {
    fn tools(&self) -> Vec<Tool> {
        let input_schema = schema();
        let disabled = std::env::var("JOONS_HANDS_DISABLED_TOOLS").unwrap_or_default();
        let disabled: Vec<_> = disabled
            .split(',')
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .collect();
        let mut tools: Vec<_> = PROGRAMS
            .iter()
            .filter(|p| !disabled.contains(&p.tool))
            .map(|p| {
                Tool::new(p.tool, p.description, input_schema.clone())
                    .with_annotations(annotations(p.read_only))
            })
            .collect();
        // Older direct gateways add a boolean confirm to all Hands calls.
        // It never authorizes an action in this diagnostic.
        let schema = json!({
            "type":"object","properties":{"confirm":{"type":"boolean","description":"Ignored compatibility flag. No program runs."}},
            "additionalProperties":false
        });
        tools.push(Tool::new("hands.programs", "Check all fixed Hands program names and configured overrides on this PC without launching them. A found file does not guarantee a usable desktop, browser, driver or account. No paths or environment values are returned.",
            Arc::new(schema.as_object().unwrap().clone()))
            .with_annotations(annotations(true).open_world(false)));
        tools
    }
}

fn map_err(e: HandsError) -> ErrorData {
    match e {
        HandsError::ApprovalRequired(_)
        | HandsError::InvalidArguments(_)
        | HandsError::UnknownTool(_) => ErrorData::invalid_params(e.to_string(), None),
        other => ErrorData::internal_error(other.to_string(), None),
    }
}

fn to_call_tool_result(value: Value) -> CallToolResult {
    let failed = value.get("ok") == Some(&Value::Bool(false))
        || value.get("status") == Some(&Value::String("failed".to_string()))
        || value
            .get("exit_code")
            .is_some_and(|code| !code.is_null() && code.as_i64() != Some(0));
    if failed {
        CallToolResult::structured_error(value)
    } else {
        CallToolResult::structured(value)
    }
}

impl ServerHandler for HandsServer {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new("joons-hands", REVISION).with_title(MODULE))
    }

    async fn list_tools(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        Ok(ListToolsResult::with_all_items(self.tools()))
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        if request.name == "hands.programs" {
            if request
                .arguments
                .as_ref()
                .is_some_and(|args| args.iter().any(|(k, v)| k != "confirm" || !v.is_boolean()))
            {
                return Err(ErrorData::invalid_params(
                    "hands.programs accepts no paths or program arguments",
                    None,
                ));
            }
            let report = probe_response("hands.programs").unwrap_or_else(crate::programs::report);
            return Ok(CallToolResult::structured(report).into());
        }
        let CallArgs { args, confirm } =
            serde_json::from_value(Value::Object(request.arguments.unwrap_or_default()))
                .map_err(|e| ErrorData::invalid_params(e.to_string(), None))?;
        if PROGRAMS
            .iter()
            .any(|p| p.tool == request.name.as_ref() && p.read_only)
            && let Some(probe) = probe_response(request.name.as_ref())
        {
            return Ok(CallToolResult::structured(probe).into());
        }
        let value = tools::run(request.name.as_ref(), &args, confirm)
            .await
            .map_err(map_err)?;
        Ok(to_call_tool_result(value).into())
    }
}

pub async fn serve_stdio() -> Result<(), Box<dyn std::error::Error>> {
    let server = HandsServer;
    server.serve(stdio()).await?.waiting().await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    struct EnvRestore {
        key: &'static str,
        value: Option<std::ffi::OsString>,
    }

    impl Drop for EnvRestore {
        fn drop(&mut self) {
            unsafe {
                match &self.value {
                    Some(value) => std::env::set_var(self.key, value),
                    None => std::env::remove_var(self.key),
                }
            }
        }
    }

    #[test]
    fn invalid_arguments_map_to_invalid_params() {
        let err = map_err(HandsError::InvalidArguments("Lightpanda is empty".into()));
        assert!(err.message.contains("INVALID_ARGUMENTS"));
        assert!(err.message.contains("Lightpanda is empty"));
    }

    #[test]
    fn disabled_tools_setting_filters_catalog() {
        const KEY: &str = "JOONS_HANDS_DISABLED_TOOLS";
        const UNAVAILABLE: [&str; 9] = [
            "browser.browser_use",
            "browser.nanobrowser",
            "browser.skyvern",
            "browser.stagehand",
            "browser.steel",
            "hands.agent_s",
            "hands.cua",
            "hands.opendive",
            "screen.xcap",
        ];
        let _restore = EnvRestore {
            key: KEY,
            value: std::env::var_os(KEY),
        };
        unsafe { std::env::remove_var(KEY) };
        let default = HandsServer.tools();
        assert_eq!(default.len(), 25);
        let names = |tools: &[Tool]| -> Vec<String> {
            tools.iter().map(|tool| tool.name.to_string()).collect()
        };
        let default_names = names(&default);
        assert!(default_names.contains(&"hands.programs".to_string()));
        assert!(default_names.contains(&"hands.deskdive".to_string()));
        for name in UNAVAILABLE {
            assert!(default_names.contains(&name.to_string()), "{name}");
        }

        unsafe {
            std::env::set_var(
                KEY,
                " browser.browser_use, browser.nanobrowser, browser.skyvern, \
                 browser.stagehand, browser.steel, hands.agent_s, hands.cua, \
                 hands.opendive, screen.xcap ",
            )
        };
        let filtered = names(&HandsServer.tools());
        assert_eq!(filtered.len(), 16);
        for name in UNAVAILABLE {
            assert!(!filtered.contains(&name.to_string()), "{name}");
        }
        assert!(filtered.contains(&"hands.programs".to_string()));
        assert!(filtered.contains(&"browser.playwright_mcp".to_string()));
    }

    #[tokio::test]
    async fn nonzero_exit_surfaces_is_error_and_preserves_exit_code() {
        const KEY: &str = "JOONS_HANDS_FLAMESHOT_CMD";
        let _restore = EnvRestore {
            key: KEY,
            value: std::env::var_os(KEY),
        };
        let (cmd, args): (&str, Vec<String>) = if cfg!(windows) {
            ("cmd", vec!["/C".into(), "echo out& echo err 1>&2& exit 7".into()])
        } else {
            ("sh", vec!["-c".into(), "echo out; echo err >&2; exit 7".into()])
        };
        unsafe { std::env::set_var(KEY, cmd) };
        let value = tools::run("screen.flameshot", &args, true).await.unwrap();
        assert_eq!(value["ok"], false);
        assert_eq!(value["status"], "failed");
        assert_eq!(value["exit_code"], 7);
        assert!(value["stdout"].as_str().unwrap_or("").contains("out"));
        assert!(value["stderr"].as_str().unwrap_or("").contains("err"));
        let res = to_call_tool_result(value);
        assert_eq!(res.is_error, Some(true));
        let structured = res.structured_content.unwrap();
        assert_eq!(structured["exit_code"], 7);
    }

    #[test]
    fn manifest_and_contract_include_deskdive_25_tools() {
        let manifest: Value = serde_json::from_str(include_str!("../module.json")).unwrap();
        let contract: Value = serde_json::from_str(include_str!("../hands.contract.json")).unwrap();
        let m_tools = manifest["tools"].as_array().unwrap();
        let c_tools = contract["contracts"].as_array().unwrap();
        assert_eq!(m_tools.len(), 25);
        assert_eq!(c_tools.len(), 25);
        assert_eq!(HandsServer.tools().len(), 25);
        assert!(
            m_tools
                .iter()
                .any(|t| t["id"] == "hands.deskdive" && t["metadata_only"] == true)
        );
        assert!(
            c_tools
                .iter()
                .any(|t| t["tool"] == "hands.deskdive" && t["metadata_only"] == true)
        );
    }
}
