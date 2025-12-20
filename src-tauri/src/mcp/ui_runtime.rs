use std::time::Duration;

use rmcp::transport::stdio;
use rmcp::ServiceExt;
use tauri::async_runtime;
use tauri::{AppHandle, Emitter};
use tokio::sync::mpsc;

use crate::mcp::logging::{log_error, log_warn};
use crate::mcp::server::AskUserService;
use crate::mcp::types::{UiRequest, UiResponse, UiResponseStatus};
use crate::mcp::ui_bridge::UiBridge;
use crate::mcp::window_state::WindowStateStore;
use crate::mcp::{builtin_tool_registry, ToolRegistry, UiBus, WindowManager};

/// 在 Tauri 启动时调用，用于启动 rmcp server 和 UI 管理任务。
pub fn spawn_mcp_and_ui(
    app_handle: AppHandle,
    bridge: UiBridge,
    window_state: WindowStateStore,
    ui_timeout: Option<Duration>,
) {
    let (ui_tx, ui_rx) = mpsc::unbounded_channel::<UiRequest>();
    let tool_registry = builtin_tool_registry();
    let window_manager = WindowManager::builtin(window_state.clone());

    // 启动 MCP server：监听 stdin/stdout，仅在通过 MCP host 调用时起作用。
    let bridge_for_mcp = bridge.clone();
    let ui_bus_for_mcp = UiBus::new(ui_tx.clone(), bridge_for_mcp.clone(), ui_timeout);
    let app_handle_for_mcp = app_handle.clone();
    async_runtime::spawn(async move {
        let service = AskUserService::new(ui_bus_for_mcp);
        match service.serve(stdio()).await {
            Ok(running) => {
                if let Err(err) = running.waiting().await {
                    log_error(
                        "spawn_mcp_and_ui",
                        format!("error while running MCP server: {err}"),
                    );
                }

                // stdio 连接已结束（stdin EOF / pipe 断开），按 stdio server 语义退出进程，
                // 避免在 MCP host/proxy 退出后残留后台进程。
                app_handle_for_mcp.exit(0);
            }
            Err(err) => {
                log_error(
                    "spawn_mcp_and_ui",
                    format!("failed to start MCP server: {err}"),
                );

                // 启动即失败通常意味着 stdio 不可用或初始化异常；直接退出以避免后台“空转”。
                app_handle_for_mcp.exit(1);
            }
        }
    });

    // 启动 UI 管理任务：接收 rmcp 工具发来的 UI 请求，并通知前端。
    let bridge_for_ui = bridge.clone();
    let registry_for_ui = tool_registry.clone();
    let window_manager_for_ui = window_manager.clone();
    async_runtime::spawn(async move {
        run_ui_manager(
            app_handle,
            bridge_for_ui,
            window_manager_for_ui,
            registry_for_ui,
            ui_rx,
        )
        .await;
    });
}

/// UI 管理任务：将 rmcp 的 UI 请求转发给前端 Vue，并负责展示窗口。
async fn run_ui_manager(
    app_handle: AppHandle,
    bridge: UiBridge,
    window_manager: WindowManager,
    tool_registry: ToolRegistry,
    mut ui_rx: mpsc::UnboundedReceiver<UiRequest>,
) {
    while let Some(req) = ui_rx.recv().await {
        let payload = match req {
            UiRequest::Interaction(p) => p,
        };

        let target_window = payload
            .ui_hints
            .as_ref()
            .and_then(|h| h.window.clone())
            .unwrap_or_else(|| tool_registry.window_kind(&payload.kind));

        let layout_profile = payload
            .ui_hints
            .as_ref()
            .and_then(|h| h.layout.clone())
            .unwrap_or_else(|| payload.kind.clone());

        let (window, _) = match window_manager
            .ensure_window(&app_handle, &target_window, &layout_profile)
            .await
        {
            Ok(w) => w,
            Err(err) => {
                log_warn(
                    "run_ui_manager",
                    format!("failed to resolve window for request {}: {err}", payload.id),
                );

                if let Some(sender) = bridge.take(&payload.id).await {
                    let _ = sender.send(UiResponse {
                        status: UiResponseStatus::Error,
                        value: None,
                        detail_message: Some(err),
                    });
                }

                continue;
            }
        };
        let emit_result = window.emit("ui:request", &payload);
        if let Err(err) = emit_result {
            log_error(
                "run_ui_manager",
                format!("failed to send interaction event to frontend: {err}"),
            );

            if let Some(sender) = bridge.take(&payload.id).await {
                let _ = sender.send(UiResponse {
                    status: UiResponseStatus::Error,
                    value: None,
                    detail_message: Some(format!(
                        "failed to send interaction event to frontend: {err}",
                    )),
                });
            }

            continue;
        }

        // 确保窗口可见并获得焦点。
        if let Err(err) = window.show() {
            log_error("run_ui_manager", format!("failed to show window: {err}"));
        }
        if let Err(err) = window.set_focus() {
            log_error(
                "run_ui_manager",
                format!("failed to set window focus: {err}"),
            );
        }
    }
}
