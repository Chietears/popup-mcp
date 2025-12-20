use std::collections::HashMap;
use std::sync::Arc;

use tokio::sync::{oneshot, Mutex};

use crate::mcp::types::UiResponse;

/// 用于在 rmcp 工具和 Tauri 命令之间传递一次性响应通道的桥接结构。
#[derive(Clone)]
pub struct UiBridge(Arc<UiBridgeInner>);

struct UiBridgeInner {
    pending: Mutex<HashMap<String, oneshot::Sender<UiResponse>>>,
}

impl UiBridge {
    /// 创建一个新的桥接实例。
    pub fn new() -> Self {
        Self(Arc::new(UiBridgeInner {
            pending: Mutex::new(HashMap::new()),
        }))
    }

    /// 在映射中注册一个等待中的响应通道。
    pub async fn insert(&self, id: String, tx: oneshot::Sender<UiResponse>) {
        let mut map = self.0.pending.lock().await;
        map.insert(id, tx);
    }

    /// 取出并移除指定 ID 对应的响应通道。
    pub async fn take(&self, id: &str) -> Option<oneshot::Sender<UiResponse>> {
        let mut map = self.0.pending.lock().await;
        map.remove(id)
    }
}

/// 供外部使用的桥接创建函数，避免直接依赖内部实现。
pub fn new_ui_bridge() -> UiBridge {
    UiBridge::new()
}
