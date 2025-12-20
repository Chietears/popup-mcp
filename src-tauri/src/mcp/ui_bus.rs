use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use rmcp::model::ErrorData as McpError;
use serde_json::Value;
use tokio::sync::oneshot;
use tokio::time;

use crate::mcp::types::{
    InteractionPayload, InteractionUiHints, UiRequest, UiResponse, UiResponseStatus,
};
use crate::mcp::ui_bridge::UiBridge;

/// 为 UI 交互生成递增的请求 ID。
static NEXT_REQUEST_ID: AtomicU64 = AtomicU64::new(1);

fn next_request_id() -> String {
    NEXT_REQUEST_ID.fetch_add(1, Ordering::Relaxed).to_string()
}

/// UI 总线：负责将任意交互请求发送到前端并等待响应。
#[derive(Clone)]
pub struct UiBus {
    ui_tx: tokio::sync::mpsc::UnboundedSender<UiRequest>,
    bridge: UiBridge,
    ui_timeout: Option<Duration>,
}

/// 前端往返结果，包含请求 ID 便于上层处理。
pub struct UiExchange {
    pub response: UiResponse,
}

impl UiBus {
    pub fn new(
        ui_tx: tokio::sync::mpsc::UnboundedSender<UiRequest>,
        bridge: UiBridge,
        ui_timeout: Option<Duration>,
    ) -> Self {
        Self {
            ui_tx,
            bridge,
            ui_timeout,
        }
    }

    /// 发送交互请求并等待 UI 响应。
    ///
    /// `build_request` 会在生成请求 ID 后被调用，用于把 ID 注入 payload。
    pub async fn dispatch<F>(
        &self,
        kind: &str,
        ui_hints: Option<InteractionUiHints>,
        build_request: F,
    ) -> Result<UiExchange, McpError>
    where
        F: FnOnce(&str) -> Value,
    {
        let id = next_request_id();
        let (tx, rx) = oneshot::channel::<UiResponse>();
        self.bridge.insert(id.clone(), tx).await;

        let payload = InteractionPayload {
            id: id.clone(),
            kind: kind.to_string(),
            request: build_request(&id),
            ui_hints,
        };

        if self.ui_tx.send(UiRequest::Interaction(payload)).is_err() {
            let _ = self.bridge.take(&id).await;
            return Err(McpError::internal_error(
                "failed to send UI interaction request",
                None,
            ));
        }

        let received = match self.ui_timeout {
            Some(timeout) => match time::timeout(timeout, rx).await {
                Ok(res) => res,
                Err(_) => {
                    let _ = self.bridge.take(&id).await;
                    return Ok(UiExchange {
                        response: UiResponse {
                            status: UiResponseStatus::Timeout,
                            value: None,
                            detail_message: Some(
                                "Timed out while waiting for UI response".to_string(),
                            ),
                        },
                    });
                }
            },
            None => rx.await,
        };

        let response = match received {
            Ok(r) => r,
            Err(_) => UiResponse {
                status: UiResponseStatus::Cancelled,
                value: None,
                detail_message: Some(
                    "UI response channel closed (treated as user cancellation)".to_string(),
                ),
            },
        };

        Ok(UiExchange { response })
    }
}
