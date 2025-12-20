use std::fmt::Display;

/// 简单的错误日志输出工具，统一日志前缀格式。
pub fn log_error(context: &str, message: impl Display) {
    eprintln!("[ERROR][{}] {}", context, message);
}

/// 简单的警告日志输出工具。
pub fn log_warn(context: &str, message: impl Display) {
    eprintln!("[WARN][{}] {}", context, message);
}
