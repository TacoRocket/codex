use super::*;
use crate::tools::handlers::multi_agents_spec::create_close_completed_agents_tool;
use codex_tools::ToolSpec;

pub(crate) struct Handler;

#[async_trait::async_trait]
impl ToolExecutor<ToolInvocation> for Handler {
    fn tool_name(&self) -> ToolName {
        ToolName::plain("close_completed_agents")
    }

    fn spec(&self) -> ToolSpec {
        create_close_completed_agents_tool()
    }

    async fn handle(
        &self,
        invocation: ToolInvocation,
    ) -> Result<Box<dyn crate::tools::context::ToolOutput>, FunctionCallError> {
        let ToolInvocation {
            session, payload, ..
        } = invocation;
        let _arguments = function_arguments(payload)?;
        let closed_count = session
            .services
            .agent_control
            .close_finalized_leaf_agents()
            .await
            .map_err(collab_spawn_error)?;

        Ok(boxed_tool_output(CloseCompletedAgentsResult {
            closed_count,
        }))
    }
}

impl CoreToolRuntime for Handler {
    fn matches_kind(&self, payload: &ToolPayload) -> bool {
        matches!(payload, ToolPayload::Function { .. })
    }
}

#[derive(Debug, Serialize)]
pub(crate) struct CloseCompletedAgentsResult {
    closed_count: usize,
}

impl ToolOutput for CloseCompletedAgentsResult {
    fn log_preview(&self) -> String {
        tool_output_json_text(self, "close_completed_agents")
    }

    fn success_for_logging(&self) -> bool {
        true
    }

    fn to_response_item(&self, call_id: &str, payload: &ToolPayload) -> ResponseInputItem {
        tool_output_response_item(call_id, payload, self, Some(true), "close_completed_agents")
    }

    fn code_mode_result(&self, _payload: &ToolPayload) -> JsonValue {
        tool_output_code_mode_result(self, "close_completed_agents")
    }
}
