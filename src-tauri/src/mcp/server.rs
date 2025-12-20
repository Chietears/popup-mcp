use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{CallToolResult, ErrorData as McpError, ServerCapabilities, ServerInfo};
use rmcp::{tool, tool_handler, tool_router};

use crate::mcp::tool_registry::{AskUserQuestionTool, ConfirmActionTool, UiTool};
use crate::mcp::types::{
    AskUserQuestionAnswer, AskUserQuestionParams, AskUserQuestionUiPayload, ConfirmActionParams,
    ConfirmActionResult, ConfirmDialogUiPayload, InteractionUiHints, UiResponseStatus,
};
use crate::mcp::UiBus;

/// MCP server 的具体实现结构体，负责处理工具调用并转发到 UI。
#[derive(Clone)]
pub struct AskUserService {
    tool_router: ToolRouter<AskUserService>,
    ui_bus: UiBus,
}

#[tool_router]
impl AskUserService {
    /// 创建新的服务实例。
    pub fn new(ui_bus: UiBus) -> Self {
        Self {
            tool_router: Self::tool_router(),
            ui_bus,
        }
    }

    /// ask-user-question 工具：向用户提出至少 1 个选择题，问题数量不限，每个问题至少 2 个选项（无上限）。
    ///
    /// 支持单选或多选模式，自动添加"其他"选项供用户输入自定义答案。
    /// 结果中除了逐题答案外，还包含一个可选的全局额外说明字段 extraInfo。
    #[tool(
        description = "Ask multi-choice questions with auto-added Other input; returns { answers: string[], extraInfo?: string | null } where each answers[i] is \"question → label\" (multi-select labels joined by \", \"; other input returns the raw user text without an \"Other -\" prefix)."
    )]
    pub async fn ask_user_question(
        &self,
        Parameters(params): Parameters<AskUserQuestionParams>,
    ) -> Result<CallToolResult, McpError> {
        // 1. 验证参数
        if params.questions.is_empty() {
            return Err(McpError::invalid_params(
                "the `questions` array must contain at least one question",
                None,
            ));
        }
        if params.topic.trim().is_empty() {
            return Err(McpError::invalid_params("topic must not be empty", None));
        }

        for (idx, q) in params.questions.iter().enumerate() {
            if q.options.len() < 2 {
                return Err(McpError::invalid_params(
                    format!(
                        "question {} must have at least 2 options (got {})",
                        idx + 1,
                        q.options.len()
                    ),
                    None,
                ));
            }
            if q.question.trim().is_empty() {
                return Err(McpError::invalid_params(
                    format!("question {} text must not be empty", idx + 1),
                    None,
                ));
            }
            if q.header.trim().is_empty() {
                return Err(McpError::invalid_params(
                    format!("question {} header must not be empty", idx + 1),
                    None,
                ));
            }
        }

        // 2. 通过 UI 总线发送交互并等待响应。
        let exchange = self
            .ui_bus
            .dispatch(
                "ask-user-question",
                Some(InteractionUiHints {
                    window: Some(AskUserQuestionTool::WINDOW_KIND.to_string()),
                    layout: Some("ask-user-question".to_string()),
                }),
                |_id| {
                    serde_json::to_value(AskUserQuestionUiPayload {
                        questions: params.questions.clone(),
                        topic: params.topic.clone(),
                    })
                    .unwrap_or_else(
                        |_| {
                            serde_json::json!({
                                "questions": params.questions,
                                "topic": params.topic,
                            })
                        },
                    )
                },
            )
            .await?;
        let ui_response = exchange.response;

        // 3. 构造结果
        match ui_response.status {
            UiResponseStatus::Ok => {
                // 解析 answers JSON：支持 answers 列表与可选的 extraInfo 字段。
                let answers: AskUserQuestionAnswer =
                    serde_json::from_str(ui_response.value.as_deref().unwrap_or("{}"))
                        .unwrap_or_else(|_| AskUserQuestionAnswer {
                            answers: Vec::new(),
                            extra_info: None,
                        });
                Ok(CallToolResult::structured(serde_json::json!(answers)))
            }
            UiResponseStatus::Cancelled => Ok(CallToolResult::structured(serde_json::json!({
                "status": "cancelled",
                "cancelReason": ui_response.detail_message,
            }))),
            UiResponseStatus::Timeout => Ok(CallToolResult::structured_error(serde_json::json!({
                "status": "timeout",
                "errorMessage": ui_response
                    .detail_message
                    .unwrap_or_else(|| "Timed out while waiting for user answer".to_string()),
            }))),
            UiResponseStatus::Error => Ok(CallToolResult::structured_error(serde_json::json!({
                "status": "error",
                "errorMessage": ui_response
                    .detail_message
                    .unwrap_or_else(|| "An error occurred while processing the UI request".to_string()),
            }))),
        }
    }
    /// confirm-action 工具：展示确认对话框，返回用户是否确认。
    #[tool(description = "Get user confirmation before performing an action.")]
    pub async fn confirm_action(
        &self,
        Parameters(params): Parameters<ConfirmActionParams>,
    ) -> Result<CallToolResult, McpError> {
        if params.title.trim().is_empty() {
            return Err(McpError::invalid_params("title must not be empty", None));
        }
        if params.message.trim().is_empty() {
            return Err(McpError::invalid_params("message must not be empty", None));
        }
        if params.topic.trim().is_empty() {
            return Err(McpError::invalid_params("topic must not be empty", None));
        }

        let confirm_label = params.confirm_label.unwrap_or_else(|| "确认".to_string());
        let cancel_label = params.cancel_label.unwrap_or_else(|| "取消".to_string());
        let danger = params.danger.unwrap_or(false);
        let default_confirm = params.default_confirm.unwrap_or(true);

        let exchange = self
            .ui_bus
            .dispatch(
                "confirm-action",
                Some(InteractionUiHints {
                    window: Some(ConfirmActionTool::WINDOW_KIND.to_string()),
                    layout: Some("confirm-action".to_string()),
                }),
                |_id| {
                    serde_json::to_value(ConfirmDialogUiPayload {
                        title: params.title.clone(),
                        message: params.message.clone(),
                        confirm_label: confirm_label.clone(),
                        cancel_label: cancel_label.clone(),
                        danger,
                        default_confirm,
                        topic: params.topic.clone(),
                    })
                    .unwrap_or_else(|_| {
                        serde_json::json!({
                            "title": params.title,
                            "message": params.message,
                            "confirmLabel": confirm_label,
                            "cancelLabel": cancel_label,
                            "danger": danger,
                            "defaultConfirm": default_confirm,
                            "topic": params.topic,
                        })
                    })
                },
            )
            .await?;
        let ui_response = exchange.response;

        match ui_response.status {
            UiResponseStatus::Ok => {
                let result: ConfirmActionResult =
                    serde_json::from_str(ui_response.value.as_deref().unwrap_or("{}"))
                        .unwrap_or(ConfirmActionResult { confirmed: false });
                Ok(CallToolResult::structured(serde_json::json!(result)))
            }
            UiResponseStatus::Cancelled => Ok(CallToolResult::structured(serde_json::json!({
                "status": "cancelled",
                "errorMessage": ui_response
                    .detail_message
                    .unwrap_or_else(|| "User cancelled the operation".to_string()),
            }))),
            UiResponseStatus::Timeout => Ok(CallToolResult::structured_error(serde_json::json!({
                "status": "timeout",
                "errorMessage": ui_response
                    .detail_message
                    .unwrap_or_else(|| "Timed out while waiting for user confirmation".to_string()),
            }))),
            UiResponseStatus::Error => Ok(CallToolResult::structured_error(serde_json::json!({
                "status": "error",
                "errorMessage": ui_response
                    .detail_message
                    .unwrap_or_else(|| "An error occurred while displaying the confirmation dialog".to_string()),
            }))),
        }
    }
}

#[tool_handler]
impl rmcp::handler::server::ServerHandler for AskUserService {
    fn get_info(&self) -> ServerInfo {
        ServerInfo {
            instructions: Some(
                "MCP server that asks the user multiple-choice questions in a Tauri window, supporting multiple questions and single/multi-select modes."
                    .into(),
            ),
            capabilities: ServerCapabilities::builder()
                .enable_tools()
                .build(),
            ..Default::default()
        }
    }
}
