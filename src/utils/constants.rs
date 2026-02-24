/// 应用常量定义

/// 默认配置文件名
pub const CONFIG_FILE_NAME: &str = "config.js";

/// 配置目录名称
pub const CONFIG_DIR_NAME: &str = ".cometty";

/// 应用名称
pub const APP_NAME: &str = "Cometty";

/// 应用版本
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

/// 默认Shell
#[cfg(target_os = "macos")]
pub const DEFAULT_SHELL: &str = "/bin/bash";

#[cfg(target_os = "linux")]
pub const DEFAULT_SHELL: &str = "/bin/bash";

#[cfg(target_os = "windows")]
pub const DEFAULT_SHELL: &str = "cmd.exe";

/// 终端缓冲区默认行数
pub const DEFAULT_BUFFER_LINES: usize = 1000;

/// 默认终端列数
pub const DEFAULT_COLS: u16 = 80;

/// 默认终端行数
pub const DEFAULT_ROWS: u16 = 24;

/// AI缓存默认大小
pub const DEFAULT_AI_CACHE_SIZE: usize = 100;

/// AI请求超时（秒）
pub const AI_REQUEST_TIMEOUT: u64 = 30;

/// ANSI解析缓冲区大小
pub const ANSI_BUFFER_SIZE: usize = 8192;
