use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// ask-user-question 工具的参数结构体，对应 MCP 侧传入的参数。
///
/// 支持向用户提出至少 1 个选择题，问题数量不限，每个问题至少 2 个选项（无上限）。
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[schemars(
    description = "Parameters for ask-user-question; supports one or more multi-choice prompts with auto-added 'Other' free-text input. Each question must define concrete, user-facing options and must NOT add its own 'Other' option because the UI already provides a dedicated free-text 'Other' choice for every question."
)]
#[serde(rename_all = "camelCase")]
pub struct AskUserQuestionParams {
    #[schemars(description = "Questions to ask (1+)")]
    pub questions: Vec<Question>,
    #[schemars(
        description = "Topic label for this interaction; displayed in the popup window header."
    )]
    pub topic: String,
}

/// 单个问题的定义
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[schemars(
    description = "Single question definition with text, label, multi-select flag and options. For multiSelect = true, each option must represent an independent, non-overlapping choice that can be combined freely; when you need mutually exclusive combinations such as 'only A', 'only B', 'A and B', use multiSelect = false and encode those combinations as separate options.",
    inline
)]
// Codex 目前不会解析 $ref，会把被引用的复杂架构“压扁”成 string (https://github.com/openai/codex/issues/3152)
#[serde(rename_all = "camelCase")]
pub struct Question {
    /// 完整的问题文本，应以问号结尾
    #[schemars(description = "Question text ending with '?'")]
    pub question: String,
    /// 简短标签（最多 12 字符），用于显示
    #[schemars(description = "Short label (max 12 chars)")]
    pub header: String,
    /// 是否允许多选
    #[schemars(description = "Allow multiple selections")]
    pub multi_select: bool,
    /// 选项列表（至少 2 个，无上限）
    #[schemars(
        description = "2+ choice options. Do NOT include any 'Other' option here (the UI adds it automatically), and avoid options that contain each other such as 'add feature A' vs 'add feature A and B'; instead, define atomic options and rely on multiSelect to let the user pick combinations."
    )]
    #[schemars(length(min = 2))]
    pub options: Vec<QuestionOption>,
}

/// 问题选项的定义
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[schemars(
    description = "Option definition with concrete choice label and explanation",
    inline
)]
#[serde(rename_all = "camelCase")]
pub struct QuestionOption {
    /// 选项显示文本（1-5 词）
    #[schemars(
        description = "Option label = real choice text (e.g. 'Production', 'Use SQLite'). It MUST NOT be a placeholder such as 'Option A', 'Option B', 'Choice 1', '选项A', etc., and MUST NOT be an 'Other' entry (for example 'Other - I will fill later') because the UI already adds an 'Other' input for every question. For multiSelect questions, each label must describe a single atomic decision instead of overlapping combinations like 'add A and B' when there is already an 'add A' or 'add B' option."
    )]
    pub label: String,
    /// 选项说明文字
    #[schemars(
        description = "Human-readable explanation for this option. Use it to clarify what selecting this choice means (scope, trade-offs, risks), rather than repeating the label text or encoding 'Other / I will decide later' semantics."
    )]
    pub description: String,
}

/// ask-user-question 工具对应的前端弹窗负载数据，发送到 Vue 端进行展示。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AskUserQuestionUiPayload {
    pub questions: Vec<Question>,
    pub topic: String,
}

/// UI 层返回给 ask-user-question 工具的答案结构。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AskUserQuestionAnswer {
    /// 答案列表：按问题顺序输出 `question → label` 字符串（多选用 `, ` 分隔多个 label；用户自填“其他/Other”时直接为用户输入文本，不添加 `Other -` 前缀）
    pub answers: Vec<String>,
    /// 全局额外说明，可选，用于补充整份问卷的背景或备注
    pub extra_info: Option<String>,
}

/// confirm-action 工具的参数结构体。
///
/// 用于展示确认对话框，支持自定义按钮文案与危险样式。
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[schemars(
    description = "Parameters for confirm-action; configures button labels and danger style dialog"
)]
#[serde(rename_all = "camelCase")]
pub struct ConfirmActionParams {
    #[schemars(description = "Dialog title")]
    pub title: String,
    #[schemars(description = "Confirmation message")]
    pub message: String,
    #[schemars(description = "Confirm button label")]
    pub confirm_label: Option<String>,
    #[schemars(description = "Cancel button label")]
    pub cancel_label: Option<String>,
    #[schemars(description = "Mark as dangerous action")]
    pub danger: Option<bool>,
    #[schemars(description = "Focus confirm button by default")]
    pub default_confirm: Option<bool>,
    #[schemars(
        description = "Topic label displayed in the popup window header."
    )]
    pub topic: String,
}

/// confirm-action 工具的返回结果。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfirmActionResult {
    pub confirmed: bool,
}

/// 前端确认对话框的负载数据。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfirmDialogUiPayload {
    pub title: String,
    pub message: String,
    pub confirm_label: String,
    pub cancel_label: String,
    pub danger: bool,
    pub default_confirm: bool,
    pub topic: String,
}

/// 通用交互请求载荷：通过统一事件通道发送到前端。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InteractionUiHints {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub layout: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InteractionPayload {
    pub id: String,
    pub kind: String,
    pub request: serde_json::Value,
    /// 预留 UI 提示字段，后续阶段可用于窗口/动画偏好扩展。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ui_hints: Option<InteractionUiHints>,
}

/// UI 层返回给 rmcp 工具的状态。
#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum UiResponseStatus {
    Ok,
    Cancelled,
    Timeout,
    Error,
}

/// UI 层返回给 rmcp 工具的结果。
#[derive(Debug, Clone)]
pub struct UiResponse {
    pub status: UiResponseStatus,
    pub value: Option<String>,
    /// 对应 UI 返回的附加说明：
    /// - 取消时表示用户填写的原因；
    /// - 超时/错误时表示错误详情；
    /// - 成功时通常为 None。
    pub detail_message: Option<String>,
}

/// rmcp 工具发送给 UI 管理任务的请求类型。
#[derive(Debug)]
pub enum UiRequest {
    Interaction(InteractionPayload),
}
