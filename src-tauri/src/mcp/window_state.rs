use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, LogicalPosition, LogicalSize, PhysicalSize};
use time::OffsetDateTime;

use crate::mcp::logging::log_error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredPosition {
    pub x: f64,
    pub y: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub screen: Option<StoredScreen>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredScreen {
    pub width: f64,
    pub height: f64,
    pub scale: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredSize {
    pub width: f64,
    pub height: f64,
}

/// 单个布局（layout profile）的窗口状态：尺寸与位置成对存储。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayoutState {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub position: Option<StoredPosition>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<StoredSize>,
}

/// 某个窗口 label 下的所有布局状态。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WindowEntry {
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub layouts: HashMap<String, LayoutState>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WindowState {
    pub version: u8,
    /// 以窗口 label + layout profile 为 key 记录状态。
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub windows: HashMap<String, WindowEntry>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

impl Default for WindowState {
    fn default() -> Self {
        Self {
            version: 2,
            windows: HashMap::new(),
            updated_at: None,
        }
    }
}

#[derive(Clone)]
pub struct WindowStateStore {
    path: PathBuf,
    state: Arc<RwLock<WindowState>>,
}

#[derive(Debug, Clone)]
pub struct WindowGeometry {
    pub position: LogicalPosition<f64>,
    pub size: LogicalSize<f64>,
}

#[derive(Debug, Clone)]
pub struct MonitorInfo {
    pub logical_size: LogicalSize<f64>,
}

impl MonitorInfo {
    pub fn from_physical(size: PhysicalSize<u32>, scale_factor: f64) -> Self {
        Self {
            logical_size: size.to_logical(scale_factor),
        }
    }
}

impl WindowStateStore {
    pub fn initialize() -> Self {
        let path = resolve_state_file_path();
        let state = load_state_from_file(&path).unwrap_or_default();

        Self {
            path,
            state: Arc::new(RwLock::new(state)),
        }
    }

    pub async fn get_geometry(
        &self,
        app: &AppHandle,
        window_label: &str,
        layout: &str,
        default_size: LogicalSize<f64>,
    ) -> WindowGeometry {
        let monitor = current_monitor_info(app);
        let mut state = self.state.read().unwrap().clone();

        let size = resolve_size(window_label, layout, &mut state, default_size);
        let position = resolve_position(window_label, layout, &state, &size, &monitor);

        WindowGeometry { position, size }
    }

    pub async fn save_geometry(
        &self,
        app: &AppHandle,
        window_label: &str,
        layout: &str,
        position: LogicalPosition<f64>,
        size: LogicalSize<f64>,
    ) -> Result<(), String> {
        let monitor = current_monitor_info(app);
        let clamped = clamp_geometry(position, size, monitor.as_ref());
        let layout_key = normalize_layout(layout);

        {
            let mut state = self.state.write().unwrap();
            let entry = state
                .windows
                .entry(window_label.to_string())
                .or_insert_with(WindowEntry::default);

            let layout_state = entry.layouts.entry(layout_key).or_insert(LayoutState {
                position: None,
                size: None,
            });

            layout_state.position = Some(StoredPosition {
                x: clamped.position.x,
                y: clamped.position.y,
                screen: monitor.as_ref().map(|m| StoredScreen {
                    width: m.logical_size.width,
                    height: m.logical_size.height,
                    scale: 1.0,
                }),
            });

            layout_state.size = Some(StoredSize {
                width: clamped.size.width,
                height: clamped.size.height,
            });

            state.updated_at = Some(
                OffsetDateTime::now_utc()
                    .format(&time::format_description::well_known::Rfc3339)
                    .unwrap_or_default(),
            );
            state.version = 2;
        }

        save_state_to_file(&self.path, &self.state.read().unwrap())
    }
}

fn resolve_state_file_path() -> PathBuf {
    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));

    let dir = home.join(".popup-mcp");
    if let Err(err) = fs::create_dir_all(&dir) {
        log_error(
            "window_state",
            format!("failed to create state directory {}: {err}", dir.display()),
        );
    }

    dir.join("window-state.json")
}

fn load_state_from_file(path: &Path) -> Option<WindowState> {
    let content = fs::read_to_string(path).ok()?;
    serde_json::from_str(&content).ok()
}

fn save_state_to_file(path: &Path, state: &WindowState) -> Result<(), String> {
    let data = serde_json::to_string_pretty(state).map_err(|e| e.to_string())?;
    fs::write(path, data).map_err(|e| e.to_string())
}

fn current_monitor_info(app: &AppHandle) -> Option<MonitorInfo> {
    match app.primary_monitor() {
        Ok(Some(monitor)) => Some(MonitorInfo::from_physical(
            *monitor.size(),
            monitor.scale_factor(),
        )),
        _ => None,
    }
}

fn resolve_size(
    window_label: &str,
    layout: &str,
    state: &mut WindowState,
    default_size: LogicalSize<f64>,
) -> LogicalSize<f64> {
    let layout_key = normalize_layout(layout);

    if let Some(entry) = state.windows.get(window_label) {
        if let Some(saved) = entry.layouts.get(&layout_key).and_then(|l| l.size.clone()) {
            return LogicalSize::new(saved.width, saved.height);
        }
    }

    default_size
}

fn resolve_position(
    window_label: &str,
    layout: &str,
    state: &WindowState,
    size: &LogicalSize<f64>,
    monitor: &Option<MonitorInfo>,
) -> LogicalPosition<f64> {
    let layout_key = normalize_layout(layout);

    let base = state
        .windows
        .get(window_label)
        .and_then(|entry| entry.layouts.get(&layout_key))
        .and_then(|layout_state| layout_state.position.clone())
        .map(|p| LogicalPosition::new(p.x, p.y))
        .unwrap_or_else(|| default_center_position(size, monitor.as_ref()));

    clamp_geometry(base, *size, monitor.as_ref()).position
}

fn clamp_geometry(
    position: LogicalPosition<f64>,
    size: LogicalSize<f64>,
    monitor: Option<&MonitorInfo>,
) -> WindowGeometry {
    let screen = monitor
        .map(|m| m.logical_size)
        .unwrap_or_else(|| LogicalSize::new(1920.0, 1080.0));

    let mut width = size.width;
    let mut height = size.height;

    if width > screen.width {
        width = screen.width.max(320.0);
    }
    if height > screen.height {
        height = screen.height.max(240.0);
    }

    let max_x = (screen.width - width).max(0.0);
    let max_y = (screen.height - height).max(0.0);

    let x = position.x.clamp(0.0, max_x);
    let y = position.y.clamp(0.0, max_y);

    WindowGeometry {
        position: LogicalPosition::new(x, y),
        size: LogicalSize::new(width, height),
    }
}

fn default_center_position(
    size: &LogicalSize<f64>,
    monitor: Option<&MonitorInfo>,
) -> LogicalPosition<f64> {
    let screen = monitor
        .map(|m| m.logical_size)
        .unwrap_or_else(|| LogicalSize::new(1920.0, 1080.0));

    let x = (screen.width - size.width) / 2.0;
    let y = (screen.height - size.height) / 2.0;

    LogicalPosition::new(x.max(0.0), y.max(0.0))
}

pub fn default_size_for_layout(layout: &str) -> LogicalSize<f64> {
    match layout {
        "ask-user-question" => LogicalSize::new(900.0, 1000.0),
        "confirm-action" => LogicalSize::new(520.0, 360.0),
        _ => LogicalSize::new(800.0, 600.0),
    }
}

fn normalize_layout(layout: &str) -> String {
    let trimmed = layout.trim();
    if trimmed.is_empty() {
        "default".to_string()
    } else {
        trimmed.to_string()
    }
}
