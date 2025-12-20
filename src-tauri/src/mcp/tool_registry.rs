use std::collections::HashMap;
use std::sync::Arc;

/// 记录一个 UI 工具的元数据。
#[derive(Debug, Clone)]
pub struct ToolDescriptor {
    pub window_kind: String,
}

/// 工具定义约束：用于统一声明 kind 与窗口绑定。
pub trait UiTool {
    const KIND: &'static str;
    const WINDOW_KIND: &'static str;
}

#[derive(Clone)]
pub struct ToolRegistry(Arc<HashMap<String, ToolDescriptor>>);

impl ToolRegistry {
    pub fn window_kind(&self, kind: &str) -> String {
        self.0
            .get(kind)
            .map(|d| d.window_kind.clone())
            .unwrap_or_else(|| kind.to_string())
    }
}

pub struct ToolRegistryBuilder {
    entries: HashMap<String, ToolDescriptor>,
}

impl ToolRegistryBuilder {
    pub fn new() -> Self {
        Self {
            entries: HashMap::new(),
        }
    }

    pub fn register<T: UiTool>(&mut self) {
        self.entries.insert(
            T::KIND.to_string(),
            ToolDescriptor {
                window_kind: T::WINDOW_KIND.to_string(),
            },
        );
    }

    pub fn build(self) -> ToolRegistry {
        ToolRegistry(Arc::new(self.entries))
    }
}

/// 内置三种工具的空类型，用于便捷注册。
pub struct AskUserQuestionTool;
impl UiTool for AskUserQuestionTool {
    const KIND: &'static str = "ask-user-question";
    const WINDOW_KIND: &'static str = "main";
}

pub struct ConfirmActionTool;
impl UiTool for ConfirmActionTool {
    const KIND: &'static str = "confirm-action";
    const WINDOW_KIND: &'static str = "main";
}

pub fn builtin_tool_registry() -> ToolRegistry {
    let mut builder = ToolRegistryBuilder::new();
    builder.register::<AskUserQuestionTool>();
    builder.register::<ConfirmActionTool>();
    builder.build()
}
