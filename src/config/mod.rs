/// 配置系统模块
pub mod js_engine;
pub mod parser;
pub mod loader;

use std::collections::HashMap;

/// 应用配置
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AppConfig {
    #[serde(default)]
    pub theme: ThemeConfig,
    #[serde(default)]
    pub layout: LayoutConfig,
    #[serde(default)]
    pub ai: AiConfig,
    #[serde(default)]
    pub keybindings: HashMap<String, String>,
    #[serde(default)]
    pub terminal: TerminalConfig,
    #[serde(default)]
    pub font: FontConfig,
}

/// 主题配置
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ThemeConfig {
    pub name: String,
    #[serde(default)]
    pub colors: HashMap<String, String>,
    #[serde(default = "default_opacity")]
    pub opacity: f32,
}

fn default_opacity() -> f32 {
    1.0
}

/// 布局配置
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct LayoutConfig {
    pub style: String,
    pub default_split: String,
    #[serde(default = "default_split_ratio")]
    pub default_split_ratio: f32,
}

fn default_split_ratio() -> f32 {
    0.5
}

/// AI配置
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AiConfig {
    pub provider: String,
    pub api_key: Option<String>,
    pub model: Option<String>,
    #[serde(default = "default_cache_size")]
    pub cache_size: u32,
    #[serde(default)]
    pub enabled: bool,
}

fn default_cache_size() -> u32 {
    100
}

/// 终端配置
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TerminalConfig {
    #[serde(default = "default_scrollback")]
    pub scrollback_lines: u32,
    #[serde(default)]
    pub shell: Option<String>,
    #[serde(default = "default_cursor_blink")]
    pub cursor_blink: bool,
    #[serde(default = "default_rows")]
    pub default_rows: u16,
    #[serde(default = "default_cols")]
    pub default_cols: u16,
}

fn default_scrollback() -> u32 {
    10000
}

fn default_cursor_blink() -> bool {
    true
}

fn default_rows() -> u16 {
    24
}

fn default_cols() -> u16 {
    80
}

/// 字体配置
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct FontConfig {
    pub family: String,
    #[serde(default = "default_font_size")]
    pub size: f32,
    #[serde(default)]
    pub use_ligatures: bool,
}

fn default_font_size() -> f32 {
    14.0
}

impl Default for ThemeConfig {
    fn default() -> Self {
        let mut colors = HashMap::new();
        colors.insert("primary".to_string(), "#00d4ff".to_string());
        colors.insert("success".to_string(), "#00d400".to_string());
        colors.insert("error".to_string(), "#ff0000".to_string());
        colors.insert("background".to_string(), "#1e1e1e".to_string());
        colors.insert("foreground".to_string(), "#d4d4d4".to_string());

        Self {
            name: "dark".to_string(),
            colors,
            opacity: 1.0,
        }
    }
}

impl Default for LayoutConfig {
    fn default() -> Self {
        Self {
            style: "split".to_string(),
            default_split: "horizontal".to_string(),
            default_split_ratio: 0.5,
        }
    }
}

impl Default for AiConfig {
    fn default() -> Self {
        Self {
            provider: "openai".to_string(),
            api_key: None,
            model: Some("gpt-4-turbo".to_string()),
            cache_size: 100,
            enabled: false,
        }
    }
}

impl Default for TerminalConfig {
    fn default() -> Self {
        Self {
            scrollback_lines: 10000,
            shell: None,
            cursor_blink: true,
            default_rows: 24,
            default_cols: 80,
        }
    }
}

impl Default for FontConfig {
    fn default() -> Self {
        Self {
            family: "Menlo".to_string(),  // macOS默认等宽字体
            size: 14.0,
            use_ligatures: false,
        }
    }
}


impl AppConfig {
    /// 合并配置（用于覆盖部分配置）
    pub fn merge(&mut self, other: AppConfig) {
        // 合并主题颜色
        for (key, value) in other.theme.colors {
            self.theme.colors.insert(key, value);
        }

        // 合并快捷键
        for (key, value) in other.keybindings {
            self.keybindings.insert(key, value);
        }

        // 覆盖其他字段
        if !other.theme.name.is_empty() {
            self.theme.name = other.theme.name;
        }
        if !other.layout.style.is_empty() {
            self.layout.style = other.layout.style;
        }
        if other.ai.api_key.is_some() {
            self.ai.api_key = other.ai.api_key;
        }
        if other.terminal.shell.is_some() {
            self.terminal.shell = other.terminal.shell;
        }
    }

    /// 验证配置
    pub fn validate(&self) -> Result<(), String> {
        // 验证分割比例
        if self.layout.default_split_ratio <= 0.0 || self.layout.default_split_ratio >= 1.0 {
            return Err("Split ratio must be between 0 and 1".to_string());
        }

        // 验证字体大小
        if self.font.size <= 0.0 {
            return Err("Font size must be positive".to_string());
        }

        // 验证终端尺寸
        if self.terminal.default_rows == 0 || self.terminal.default_cols == 0 {
            return Err("Terminal size must be positive".to_string());
        }

        Ok(())
    }

    /// 获取实际使用的Shell路径
    pub fn get_shell(&self) -> String {
        self.terminal
            .shell
            .clone()
            .unwrap_or_else(crate::utils::shell_helpers::get_shell)
    }

    /// 获取快捷键绑定列表（用于KeybindManager）
    pub fn get_keybindings(&self) -> Vec<(String, String)> {
        self.keybindings
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = AppConfig::default();
        assert_eq!(config.theme.name, "dark");
        assert_eq!(config.layout.default_split, "horizontal");
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_config_merge() {
        let mut base = AppConfig::default();
        let mut override_config = AppConfig::default();
        override_config.theme.name = "light".to_string();
        override_config.keybindings.insert("Ctrl+D".to_string(), "split:horizontal".to_string());

        base.merge(override_config);

        assert_eq!(base.theme.name, "light");
        assert!(base.keybindings.contains_key("Ctrl+D"));
    }

    #[test]
    fn test_config_validation() {
        let mut config = AppConfig::default();
        assert!(config.validate().is_ok());

        config.layout.default_split_ratio = 1.5;
        assert!(config.validate().is_err());

        config.layout.default_split_ratio = 0.5;
        config.font.size = -1.0;
        assert!(config.validate().is_err());
    }
}