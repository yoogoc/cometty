//! Prompt模板管理
//! 为不同AI任务提供预定义的提示模板

use std::collections::HashMap;

/// Prompt模板
#[derive(Clone, Debug)]
pub struct PromptTemplate {
    /// 模板名称
    pub name: String,
    /// 模板内容（包含占位符）
    pub template: String,
    /// 占位符列表
    pub placeholders: Vec<String>,
}

impl PromptTemplate {
    pub fn new(name: &str, template: &str) -> Self {
        let placeholders = Self::extract_placeholders(template);
        Self {
            name: name.to_string(),
            template: template.to_string(),
            placeholders,
        }
    }

    /// 提取模板中的占位符
    fn extract_placeholders(template: &str) -> Vec<String> {
        let mut placeholders = Vec::new();
        let mut start = 0;

        while let Some(open) = template[start..].find("{{") {
            let open_idx = start + open;
            if let Some(close) = template[open_idx..].find("}}") {
                let placeholder = template[open_idx + 2..open_idx + close].trim().to_string();
                if !placeholders.contains(&placeholder) {
                    placeholders.push(placeholder);
                }
                start = open_idx + close + 2;
            } else {
                break;
            }
        }

        placeholders
    }

    /// 渲染模板
    pub fn render(&self, vars: &HashMap<String, String>) -> String {
        let mut result = self.template.clone();

        for (key, value) in vars {
            let placeholder = format!("{{{{{}}}}}", key);
            result = result.replace(&placeholder, value);
        }

        result
    }

    /// 快速渲染（单个变量）
    pub fn render_single(&self, key: &str, value: &str) -> String {
        let mut vars = HashMap::new();
        vars.insert(key.to_string(), value.to_string());
        self.render(&vars)
    }
}

/// Prompt模板库
pub struct PromptLibrary {
    templates: HashMap<String, PromptTemplate>,
}

impl PromptLibrary {
    pub fn new() -> Self {
        let mut library = Self {
            templates: HashMap::new(),
        };
        library.load_defaults();
        library
    }

    /// 加载默认模板
    fn load_defaults(&mut self) {
        // 命令建议模板
        self.add(PromptTemplate::new(
            "command_suggestion",
            r#"You are a terminal command assistant. Based on the user's partial input, suggest the most likely commands they want to run.

User input: {{input}}
Current directory: {{cwd}}
Shell: {{shell}}

Provide up to 3 command suggestions, one per line. Only output the commands, no explanations."#,
        ));

        // 自然语言转命令
        self.add(PromptTemplate::new(
            "nl_to_command",
            r#"Convert the following natural language description to a terminal command.

Description: {{description}}
Operating System: {{os}}
Shell: {{shell}}

Output only the command, nothing else."#,
        ));

        // 命令解释
        self.add(PromptTemplate::new(
            "explain_command",
            r#"Explain what the following terminal command does in simple terms.

Command: {{command}}

Provide a brief, clear explanation."#,
        ));

        // 错误诊断
        self.add(PromptTemplate::new(
            "diagnose_error",
            r#"Analyze the following terminal error and suggest how to fix it.

Command that failed: {{command}}
Error message: {{error}}

Provide:
1. Brief explanation of the error
2. Suggested fix"#,
        ));

        // 通用聊天（终端上下文）
        self.add(PromptTemplate::new(
            "terminal_chat",
            r#"You are a helpful terminal assistant. Answer the user's question in the context of terminal/shell usage.

User question: {{question}}

Keep your response concise and practical."#,
        ));
    }

    /// 添加模板
    pub fn add(&mut self, template: PromptTemplate) {
        self.templates.insert(template.name.clone(), template);
    }

    /// 获取模板
    pub fn get(&self, name: &str) -> Option<&PromptTemplate> {
        self.templates.get(name)
    }

    /// 渲染模板
    pub fn render(&self, name: &str, vars: &HashMap<String, String>) -> Option<String> {
        self.get(name).map(|t| t.render(vars))
    }

    /// 列出所有模板
    pub fn list(&self) -> Vec<&str> {
        self.templates.keys().map(|s| s.as_str()).collect()
    }
}

impl Default for PromptLibrary {
    fn default() -> Self {
        Self::new()
    }
}

/// 快速构建变量映射的宏
#[macro_export]
macro_rules! prompt_vars {
    ($($key:expr => $value:expr),* $(,)?) => {{
        let mut map = std::collections::HashMap::new();
        $(
            map.insert($key.to_string(), $value.to_string());
        )*
        map
    }};
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_template_placeholders() {
        let template = PromptTemplate::new("test", "Hello {{name}}, your score is {{score}}.");
        assert_eq!(template.placeholders.len(), 2);
        assert!(template.placeholders.contains(&"name".to_string()));
        assert!(template.placeholders.contains(&"score".to_string()));
    }

    #[test]
    fn test_template_render() {
        let template = PromptTemplate::new("test", "Hello {{name}}!");
        let mut vars = HashMap::new();
        vars.insert("name".to_string(), "World".to_string());

        let result = template.render(&vars);
        assert_eq!(result, "Hello World!");
    }

    #[test]
    fn test_template_render_single() {
        let template = PromptTemplate::new("test", "Value: {{value}}");
        let result = template.render_single("value", "42");
        assert_eq!(result, "Value: 42");
    }

    #[test]
    fn test_prompt_library() {
        let library = PromptLibrary::new();

        // 验证默认模板已加载
        assert!(library.get("command_suggestion").is_some());
        assert!(library.get("explain_command").is_some());
    }

    #[test]
    fn test_prompt_library_render() {
        let library = PromptLibrary::new();
        let mut vars = HashMap::new();
        vars.insert("command".to_string(), "ls -la".to_string());

        let result = library.render("explain_command", &vars).unwrap();
        assert!(result.contains("ls -la"));
    }
}