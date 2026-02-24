use std::env;

/// 获取用户的Shell环境变量
pub fn get_shell() -> String {
    env::var("SHELL")
        .or_else(|_| env::var("COMSPEC"))
        .unwrap_or_else(|_| super::constants::DEFAULT_SHELL.to_string())
}

/// 获取用户主目录
pub fn get_home_dir() -> Option<std::path::PathBuf> {
    dirs::home_dir()
}

/// 获取配置目录路径 (~/.config/cometty 或 ~/.cometty)
pub fn get_config_dir() -> std::path::PathBuf {
    #[cfg(target_os = "macos")]
    {
        if let Some(home) = get_home_dir() {
            return home.join(".config/cometty");
        }
    }

    #[cfg(target_os = "linux")]
    {
        if let Some(home) = get_home_dir() {
            return home.join(".config/cometty");
        }
    }

    #[cfg(target_os = "windows")]
    {
        if let Ok(appdata) = env::var("APPDATA") {
            return std::path::PathBuf::from(appdata).join("cometty");
        }
    }

    get_home_dir()
        .map(|h| h.join(super::constants::CONFIG_DIR_NAME))
        .unwrap_or_else(|| std::path::PathBuf::from(super::constants::CONFIG_DIR_NAME))
}

/// 获取配置文件路径
pub fn get_config_file() -> Option<std::path::PathBuf> {
    let config_dir = get_config_dir();
    if config_dir.exists() {
        Some(config_dir.join(super::constants::CONFIG_FILE_NAME))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_shell() {
        let shell = get_shell();
        assert!(!shell.is_empty());
    }

    #[test]
    fn test_get_home_dir() {
        let home = get_home_dir();
        assert!(home.is_some());
    }
}
