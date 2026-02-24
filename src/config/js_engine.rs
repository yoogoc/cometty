//! JavaScript配置引擎
//! 解析config.js配置文件，支持简单的JavaScript对象语法

use crate::error::{AppError, AppResult};
use std::path::PathBuf;

/// JavaScript配置引擎
/// 注意：这是一个简化的解析器，支持基本的JS对象语法
/// 完整的JavaScript支持需要等待Boa引擎兼容性修复
pub struct BoaEngine {
    config_path: PathBuf,
    content: String,
}

impl BoaEngine {
    pub fn new(config_path: PathBuf) -> AppResult<Self> {
        let content = std::fs::read_to_string(&config_path)
            .map_err(|e| AppError::config(format!("Failed to read config file: {}", e)))?;

        Ok(Self { config_path, content })
    }

    /// 加载配置
    pub fn load_config(&mut self) -> AppResult<super::AppConfig> {
        tracing::info!("Loading JavaScript config from: {:?}", self.config_path);

        // 预处理：移除注释
        let content = self.remove_comments(&self.content);

        // 尝试提取config对象
        let config_json = self.extract_config_object(&content)?;

        // 解析为AppConfig
        let config: super::AppConfig = serde_json::from_str(&config_json)
            .map_err(|e| AppError::config(format!("Failed to parse config: {}", e)))?;

        tracing::debug!("Config loaded successfully");
        Ok(config)
    }

    /// 移除JavaScript注释
    fn remove_comments(&self, content: &str) -> String {
        let mut result = String::new();
        let mut in_string = false;
        let mut string_char = ' ';
        let mut in_single_comment = false;
        let mut in_multi_comment = false;
        let chars: Vec<char> = content.chars().collect();
        let len = chars.len();
        let mut i = 0;

        while i < len {
            let c = chars[i];
            let next = if i + 1 < len { Some(chars[i + 1]) } else { None };

            if in_single_comment {
                if c == '\n' {
                    in_single_comment = false;
                    result.push(c);
                }
                i += 1;
                continue;
            }

            if in_multi_comment {
                if c == '*' && next == Some('/') {
                    in_multi_comment = false;
                    i += 2;
                    continue;
                }
                i += 1;
                continue;
            }

            if in_string {
                result.push(c);
                if c == '\\' && i + 1 < len {
                    result.push(chars[i + 1]);
                    i += 2;
                    continue;
                }
                if c == string_char {
                    in_string = false;
                }
                i += 1;
                continue;
            }

            // 检查字符串开始
            if c == '"' || c == '\'' || c == '`' {
                in_string = true;
                string_char = c;
                result.push(c);
                i += 1;
                continue;
            }

            // 检查注释开始
            if c == '/' {
                if next == Some('/') {
                    in_single_comment = true;
                    i += 2;
                    continue;
                }
                if next == Some('*') {
                    in_multi_comment = true;
                    i += 2;
                    continue;
                }
            }

            result.push(c);
            i += 1;
        }

        result
    }

    /// 从JavaScript内容中提取config对象
    fn extract_config_object(&self, content: &str) -> AppResult<String> {
        // 尝试多种模式匹配config对象

        // 模式1: const config = { ... }
        // 模式2: module.exports = { ... }
        // 模式3: export default { ... }

        let content = content.trim();

        // 查找对象开始位置
        let obj_start = self.find_config_object_start(content)?;
        let obj_content = &content[obj_start..];

        // 提取完整的对象
        let obj_str = self.extract_object(obj_content)?;

        // 转换JavaScript对象语法为JSON
        let json_str = self.js_object_to_json(&obj_str)?;

        Ok(json_str)
    }

    /// 查找config对象的起始位置
    fn find_config_object_start(&self, content: &str) -> AppResult<usize> {
        // 尝试多种模式
        let patterns = [
            "const config =",
            "let config =",
            "var config =",
            "module.exports =",
            "export default",
            "exports =",
        ];

        for pattern in patterns {
            if let Some(pos) = content.find(pattern) {
                let after_pattern = pos + pattern.len();
                // 跳过空白，找到'{'
                if let Some(brace_pos) = content[after_pattern..].find('{') {
                    return Ok(after_pattern + brace_pos);
                }
            }
        }

        // 如果没有找到模式，尝试直接查找第一个'{'
        content
            .find('{')
            .ok_or_else(|| AppError::config("No config object found in file".to_string()))
    }

    /// 提取完整的对象（处理嵌套大括号）
    fn extract_object(&self, content: &str) -> AppResult<String> {
        let chars: Vec<char> = content.chars().collect();
        let mut depth = 0;
        let mut start = 0;
        let mut in_string = false;
        let mut string_char = ' ';

        for (i, &c) in chars.iter().enumerate() {
            if in_string {
                if c == '\\' {
                    continue;
                }
                if c == string_char {
                    in_string = false;
                }
                continue;
            }

            if c == '"' || c == '\'' || c == '`' {
                in_string = true;
                string_char = c;
                continue;
            }

            if c == '{' {
                if depth == 0 {
                    start = i;
                }
                depth += 1;
            } else if c == '}' {
                depth -= 1;
                if depth == 0 {
                    return Ok(content[start..=i].to_string());
                }
            }
        }

        Err(AppError::config("Unbalanced braces in config object".to_string()))
    }

    /// 将JavaScript对象语法转换为JSON
    fn js_object_to_json(&self, js_obj: &str) -> AppResult<String> {
        let mut result = String::new();
        let chars: Vec<char> = js_obj.chars().collect();
        let len = chars.len();
        let mut i = 0;
        let mut in_string = false;
        let mut string_char = ' ';

        while i < len {
            let c = chars[i];

            // 处理字符串
            if in_string {
                result.push(c);
                if c == '\\' && i + 1 < len {
                    result.push(chars[i + 1]);
                    i += 2;
                    continue;
                }
                if c == string_char {
                    in_string = false;
                }
                i += 1;
                continue;
            }

            // 字符串开始
            if c == '"' {
                in_string = true;
                string_char = c;
                result.push(c);
                i += 1;
                continue;
            }

            // 单引号转双引号
            if c == '\'' {
                in_string = true;
                string_char = c;
                result.push('"');
                i += 1;
                continue;
            }

            // 模板字符串转普通字符串
            if c == '`' {
                in_string = true;
                string_char = c;
                result.push('"');
                i += 1;
                continue;
            }

            // 处理未引用的键名
            if c.is_alphabetic() || c == '_' || c == '$' {
                let key_start = i;
                while i < len && (chars[i].is_alphanumeric() || chars[i] == '_' || chars[i] == '$') {
                    i += 1;
                }
                let key: String = chars[key_start..i].iter().collect();

                // 跳过空白
                while i < len && chars[i].is_whitespace() {
                    i += 1;
                }

                // 检查是否是键（后面跟着':'）
                if i < len && chars[i] == ':' {
                    // 处理JavaScript关键字
                    let json_key = match key.as_str() {
                        "true" | "false" | "null" => key.clone(),
                        _ => format!("\"{}\"", key),
                    };
                    result.push_str(&json_key);
                } else {
                    // 可能是值（true, false, null）
                    match key.as_str() {
                        "true" | "false" | "null" => result.push_str(&key),
                        "undefined" => result.push_str("null"),
                        _ => result.push_str(&format!("\"{}\"", key)),
                    }
                }
                continue;
            }

            // 处理尾随逗号（JSON不允许）
            if c == ',' {
                // 向前查找下一个非空白字符
                let mut j = i + 1;
                while j < len && chars[j].is_whitespace() {
                    j += 1;
                }
                // 如果下一个是 } 或 ]，跳过这个逗号
                if j < len && (chars[j] == '}' || chars[j] == ']') {
                    i += 1;
                    continue;
                }
                result.push(c);
                i += 1;
                continue;
            }

            // 其他字符直接添加
            result.push(c);
            i += 1;
        }

        Ok(result)
    }

    /// 执行自定义命令（从config.js中定义的commands）
    pub fn eval_command(&mut self, cmd_name: &str, _args: Vec<String>) -> AppResult<String> {
        // TODO: 实现完整的JavaScript命令执行
        // 当前返回占位符
        tracing::debug!("Evaluating command: {}", cmd_name);
        Err(AppError::javascript(format!(
            "Command execution not yet implemented: {}",
            cmd_name
        )))
    }
}

/// 从环境变量替换占位符
pub fn expand_env_vars(content: &str) -> String {
    let mut result = content.to_string();

    // 替换 process.env.VARIABLE 模式
    let re = regex::Regex::new(r"process\.env\.(\w+)").unwrap();
    for cap in re.captures_iter(content) {
        let var_name = &cap[1];
        let replacement = std::env::var(var_name).unwrap_or_default();
        result = result.replace(&cap[0], &format!("\"{}\"", replacement));
    }

    result
}

/// 简单的配置文件生成器（用于创建默认配置）
pub fn generate_default_config_js() -> String {
    r##"// Cometty Configuration
// Documentation: https://github.com/cometty/cometty

const config = {
  // Theme settings
  theme: {
    name: "dark",
    colors: {
      primary: "#00d4ff",
      success: "#00d400",
      error: "#ff0000",
      background: "#1e1e1e",
      foreground: "#d4d4d4"
    },
    opacity: 1.0
  },

  // Layout settings
  layout: {
    style: "split",
    default_split: "horizontal",
    default_split_ratio: 0.5
  },

  // Terminal settings
  terminal: {
    scrollback_lines: 10000,
    cursor_blink: true,
    default_rows: 24,
    default_cols: 80
  },

  // Font settings
  font: {
    family: "Menlo",
    size: 14.0,
    use_ligatures: false
  },

  // AI settings
  ai: {
    provider: "openai",
    api_key: process.env.OPENAI_API_KEY,
    model: "gpt-4-turbo",
    cache_size: 100,
    enabled: false
  },

  // Keybindings
  keybindings: {
    "Ctrl+D": "split:horizontal",
    "Ctrl+Shift+D": "split:vertical",
    "Ctrl+W": "pane:close",
    "Ctrl+Tab": "pane:next",
    "Ctrl+Shift+Tab": "pane:prev",
    "Alt+Left": "pane:left",
    "Alt+Right": "pane:right",
    "Alt+Up": "pane:up",
    "Alt+Down": "pane:down"
  }
};

module.exports = config;
"##.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_remove_comments() {
        let engine = BoaEngine {
            config_path: PathBuf::from("test.js"),
            content: String::new(),
        };

        let input = r#"
        const x = 1; // single line comment
        /* multi
           line
           comment */
        const y = "hello // not a comment";
        "#;

        let result = engine.remove_comments(input);
        assert!(!result.contains("single line comment"));
        assert!(!result.contains("multi"));
        assert!(result.contains("hello // not a comment"));
    }

    #[test]
    fn test_js_object_to_json() {
        let engine = BoaEngine {
            config_path: PathBuf::from("test.js"),
            content: String::new(),
        };

        let js_obj = r#"{ name: "test", value: 123, enabled: true, }"#;
        let json = engine.js_object_to_json(js_obj).unwrap();

        // 验证可以被解析为JSON
        let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed["name"], "test");
        assert_eq!(parsed["value"], 123);
        assert_eq!(parsed["enabled"], true);
    }

    #[test]
    fn test_extract_object() {
        let engine = BoaEngine {
            config_path: PathBuf::from("test.js"),
            content: String::new(),
        };

        let content = r#"const config = { outer: { inner: "value" } }; module.exports = config;"#;
        // 从第一个 { 开始
        let start = content.find('{').unwrap();
        let obj = engine.extract_object(&content[start..]).unwrap();

        assert!(obj.starts_with('{'));
        assert!(obj.ends_with('}'));
        assert!(obj.contains("inner"));
    }

    #[test]
    fn test_generate_default_config() {
        let config = generate_default_config_js();
        assert!(config.contains("theme"));
        assert!(config.contains("keybindings"));
        assert!(config.contains("module.exports"));
    }
}