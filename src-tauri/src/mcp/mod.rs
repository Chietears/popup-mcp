pub(crate) mod commands;
mod logging;
mod server;
mod tool_registry;
mod types;
mod ui_bridge;
mod ui_bus;
mod ui_runtime;
mod window_manager;
pub mod window_state;

pub use tool_registry::{builtin_tool_registry, ToolRegistry};
pub use ui_bridge::new_ui_bridge;
pub use ui_bus::UiBus;
pub use ui_runtime::spawn_mcp_and_ui;
pub use window_manager::WindowManager;
