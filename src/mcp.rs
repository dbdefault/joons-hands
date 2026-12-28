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
        let mut tools: Vec<_> = PROGRAMS
            .iter()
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
        HandsError::ApprovalRequired(_) | HandsError::UnknownTool(_) => {
            ErrorData::invalid_params(e.to_string(), None)
        }
        other => ErrorData::internal_error(other.to_string(), None),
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
        let value = match tools::run(request.name.as_ref(), &args, confirm).await {
            Ok(value) => value,
            Err(err) => {
                if let Some(program) = tools::program(request.name.as_ref())
                    && let Some(payload) = err.structured_failure(program.tool, program.name)
                {
                    return Ok(CallToolResult::structured_error(payload).into());
                }
                return Err(map_err(err));
            }
        };
        let response = if value.get("ok") == Some(&Value::Bool(false)) {
            CallToolResult::structured_error(value)
        } else {
            CallToolResult::structured(value)
        };
        Ok(response.into())
    }
}

pub async fn serve_stdio() -> Result<(), Box<dyn std::error::Error>> {
    let server = HandsServer;
    server.serve(stdio()).await?.waiting().await?;
    Ok(())
}
