use std::collections::HashMap;
use std::sync::Arc;

use tauri::{AppHandle, LogicalSize, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

use crate::mcp::logging::{log_error, log_warn};
use crate::mcp::window_state::{default_size_for_layout, WindowStateStore};

/// 窗口模板定义：描述一类窗口的视觉与行为特征。
#[derive(Debug, Clone)]
pub struct WindowTemplate {
    pub id: String,
    pub label: String,
    pub decorations: bool,
    pub transparent: bool,
    pub visible_on_create: bool,
    pub resizable: bool,
    pub always_on_top: bool,
    pub focus_on_show: bool,
    pub default_size: LogicalSize<f64>,
}

#[derive(Clone)]
pub struct WindowManager {
    templates: Arc<HashMap<String, WindowTemplate>>,
    store: WindowStateStore,
}

impl WindowManager {
    pub fn new(store: WindowStateStore, templates: Vec<WindowTemplate>) -> Self {
        let mut map = HashMap::new();
        for tpl in templates {
            map.insert(tpl.id.clone(), tpl);
        }

        Self {
            templates: Arc::new(map),
            store,
        }
    }

    /// 使用内置模板构建 manager。
    pub fn builtin(store: WindowStateStore) -> Self {
        Self::new(store, default_templates())
    }

    /// 根据模板 ID 获取或创建窗口，并在创建/显示前应用几何信息。
    pub async fn ensure_window(
        &self,
        app_handle: &AppHandle,
        template_id: &str,
        layout: &str,
    ) -> Result<(WebviewWindow, bool), String> {
        let template = self
            .templates
            .get(template_id)
            .or_else(|| self.templates.get("main"))
            .cloned()
            .ok_or_else(|| format!("no window template found for id {template_id}"))?;

        let window_label = template.label.clone();

        let (window, created) =
            if let Some(existing) = app_handle.get_webview_window(&window_label) {
                (existing, false)
            } else {
                (create_window_from_template(app_handle, &template)?, true)
            };

        if created {
            // 仅在创建窗口时应用几何，避免复用同一窗口时排队请求的 layout 覆盖当前展示中的尺寸。
            apply_geometry(&window, &self.store, &window_label, layout, &template).await;
        }

        Ok((window, created))
    }
}

fn default_templates() -> Vec<WindowTemplate> {
    vec![
        WindowTemplate {
            id: "main".to_string(),
            label: "main".to_string(),
            decorations: false,
            transparent: true,
            visible_on_create: false,
            resizable: true,
            always_on_top: false,
            focus_on_show: true,
            default_size: LogicalSize::new(900.0, 1000.0),
        },
    ]
}

fn create_window_from_template(
    app_handle: &AppHandle,
    template: &WindowTemplate,
) -> Result<WebviewWindow, String> {
    let mut builder =
        WebviewWindowBuilder::new(app_handle, &template.label, WebviewUrl::App("/".into()))
            .decorations(template.decorations)
            .transparent(template.transparent)
            .visible(template.visible_on_create)
            .resizable(template.resizable)
            .inner_size(template.default_size.width, template.default_size.height);

    if template.always_on_top {
        builder = builder.always_on_top(true);
    }

    builder
        .build()
        .map_err(|e| format!("failed to build window {}: {e}", template.label))
}

async fn apply_geometry(
    window: &WebviewWindow,
    store: &WindowStateStore,
    window_label: &str,
    layout: &str,
    template: &WindowTemplate,
) {
    let default_size = if layout.trim().is_empty() {
        template.default_size
    } else {
        default_size_for_layout(layout)
    };
    let geometry = store
        .get_geometry(&window.app_handle(), window_label, layout, default_size)
        .await;

    if let Err(err) = window.set_size(geometry.size) {
        log_error(
            "apply_geometry",
            format!("failed to set window size for {window_label}: {err}"),
        );
    }

    if let Err(err) = window.set_position(geometry.position) {
        log_error(
            "apply_geometry",
            format!("failed to set window position for {window_label}: {err}"),
        );
    }

    // 如果模板要求显示或聚焦，则在几何应用后处理。
    if template.visible_on_create {
        if let Err(err) = window.show() {
            log_warn(
                "apply_geometry",
                format!("show window {window_label} failed: {err}"),
            );
        }
    }

    if template.focus_on_show {
        if let Err(err) = window.set_focus() {
            log_warn(
                "apply_geometry",
                format!("focus window {window_label} failed: {err}"),
            );
        }
    }
}
