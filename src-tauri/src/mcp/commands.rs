use serde::{Deserialize, Serialize};
use tauri::{AppHandle, LogicalPosition, LogicalSize, State};

use crate::mcp::logging::log_warn;
use crate::mcp::types::{UiResponse, UiResponseStatus};
use crate::mcp::ui_bridge::UiBridge;
use crate::mcp::window_state::WindowStateStore;

/// Tauri 命令：当前端完成任意 UI 交互后，将结果回传给 rmcp 工具。
#[tauri::command]
pub async fn answer_interaction(
    state: State<'_, UiBridge>,
    request_id: String,
    status: String,
    answers: Option<String>,
    detail_message: Option<String>,
) -> Result<(), String> {
    let status_enum = match status.as_str() {
        "ok" => UiResponseStatus::Ok,
        "cancelled" => UiResponseStatus::Cancelled,
        "timeout" => UiResponseStatus::Timeout,
        "error" => UiResponseStatus::Error,
        other => {
            return Err(format!("unknown status value: {other}"));
        }
    };

    let response = UiResponse {
        status: status_enum,
        value: answers,
        detail_message,
    };

    if let Some(sender) = state.take(&request_id).await {
        let _ = sender.send(response);
    } else {
        // 如果找不到对应请求，多半是已经超时或已被处理，前端只需忽略错误。
        log_warn(
            "answer_interaction",
            format!(
                "no pending request found for ID {request_id}; it may have timed out or already been handled",
            ),
        );
    }

    Ok(())
}

#[derive(Debug, Serialize, Deserialize)]
pub struct WindowGeometryDto {
    pub position: PositionDto,
    pub size: SizeDto,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PositionDto {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SizeDto {
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct WindowStateParams {
    pub window: String,
    pub layout: Option<String>,
}

/// 获取指定窗口 + 布局的几何信息（位置 + 尺寸）。
#[tauri::command]
pub async fn get_window_state(
    app_handle: AppHandle,
    store: State<'_, WindowStateStore>,
    params: WindowStateParams,
) -> Result<WindowGeometryDto, String> {
    let layout = params.layout.unwrap_or_else(|| "default".to_string());
    let geometry = store
        .get_geometry(
            &app_handle,
            &params.window,
            &layout,
            crate::mcp::window_state::default_size_for_layout(&layout),
        )
        .await;

    Ok(WindowGeometryDto {
        position: PositionDto {
            x: geometry.position.x,
            y: geometry.position.y,
        },
        size: SizeDto {
            width: geometry.size.width,
            height: geometry.size.height,
        },
    })
}

/// 保存指定窗口 + 布局的几何信息，位置与尺寸均按 layout profile 持久化。
#[tauri::command]
pub async fn save_window_state(
    app_handle: AppHandle,
    store: State<'_, WindowStateStore>,
    params: WindowStateParams,
    position: PositionDto,
    size: SizeDto,
) -> Result<(), String> {
    let logical_position = LogicalPosition::new(position.x, position.y);
    let logical_size = LogicalSize::new(size.width, size.height);
    let layout = params.layout.unwrap_or_else(|| "default".to_string());

    store
        .save_geometry(
            &app_handle,
            &params.window,
            &layout,
            logical_position,
            logical_size,
        )
        .await
}
