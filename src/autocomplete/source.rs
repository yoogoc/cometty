//! 补全源
//! 提供不同类型的补全候选项

use std::collections::HashSet;
use std::path::PathBuf;

/// 补全候选项
#[derive(Clone, Debug)]
pub struct Completion {
    /// 补全文本（插入到命令行）
    pub text: String,
    /// 显示文本（在菜单中显示）
    pub display: String,
    /// 补全类型
    pub kind: CompletionKind,
    /// 描述信息
    pub description: Option<String>,
    /// 优先级分数（越高越靠前）
    pub score: i32,
    /// 来源
    pub source: CompletionSource,
}

impl Completion {
    pub fn new(text: String, kind: CompletionKind, source: CompletionSource) -> Self {
        Self {
            display: text.clone(),
            text,
            kind,
            description: None,
            score: 0,
            source,
        }
    }

    pub fn with_description(mut self, desc: &str) -> Self {
        self.description = Some(desc.to_string());
        self
    }

    pub fn with_score(mut self, score: i32) -> Self {
        self.score = score;
        self
    }

    pub fn with_display(mut self, display: &str) -> Self {
        self.display = display.to_string();
        self
    }
}

/// 补全类型
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompletionKind {
    /// 命令
    Command,
    /// 内置命令
    Builtin,
    /// 文件
    File,
    /// 目录
    Directory,
    /// 历史命令
    History,
    /// 环境变量
    EnvVar,
    /// 别名
    Alias,
    /// AI建议
    AiSuggestion,
    /// 自定义
    Custom,
}

impl CompletionKind {
    /// 获取图标
    pub fn icon(&self) -> &'static str {
        match self {
            CompletionKind::Command => "⚙",
            CompletionKind::Builtin => "★",
            CompletionKind::File => "📄",
            CompletionKind::Directory => "📁",
            CompletionKind::History => "⏱",
            CompletionKind::EnvVar => "$",
            CompletionKind::Alias => "→",
            CompletionKind::AiSuggestion => "🤖",
            CompletionKind::Custom => "◆",
        }
    }

    /// 获取基础优先级
    pub fn base_priority(&self) -> i32 {
        match self {
            CompletionKind::Builtin => 100,
            CompletionKind::Alias => 90,
            CompletionKind::History => 80,
            CompletionKind::Command => 70,
            CompletionKind::Directory => 60,
            CompletionKind::File => 50,
            CompletionKind::EnvVar => 40,
            CompletionKind::AiSuggestion => 75,
            CompletionKind::Custom => 30,
        }
    }
}

/// 补全来源
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompletionSource {
    /// 系统命令
    System,
    /// 历史记录
    History,
    /// 文件系统
    FileSystem,
    /// AI
    Ai,
    /// 用户自定义
    User,
}

/// 补全源提供者trait
pub trait CompletionProvider: Send + Sync {
    /// 获取补全候选项
    fn get_completions(&self, input: &str, context: &CompletionContext) -> Vec<Completion>;

    /// 提供者名称
    fn name(&self) -> &'static str;

    /// 是否启用
    fn is_enabled(&self) -> bool {
        true
    }
}

/// 补全上下文
#[derive(Clone, Debug, Default)]
pub struct CompletionContext {
    /// 当前工作目录
    pub cwd: PathBuf,
    /// 光标位置
    pub cursor_pos: usize,
    /// 完整的命令行
    pub full_line: String,
    /// 当前单词
    pub current_word: String,
    /// 单词起始位置
    pub word_start: usize,
    /// 是否在引号内
    pub in_quotes: bool,
    /// 环境变量
    pub env_vars: HashSet<String>,
}

impl CompletionContext {
    pub fn new(line: &str, cursor_pos: usize) -> Self {
        let (current_word, word_start) = Self::extract_current_word(line, cursor_pos);

        Self {
            cwd: std::env::current_dir().unwrap_or_default(),
            cursor_pos,
            full_line: line.to_string(),
            current_word,
            word_start,
            in_quotes: Self::is_in_quotes(line, cursor_pos),
            env_vars: std::env::vars().map(|(k, _)| k).collect(),
        }
    }

    fn extract_current_word(line: &str, cursor_pos: usize) -> (String, usize) {
        let before_cursor = &line[..cursor_pos.min(line.len())];

        // 从光标位置向前查找单词开始
        let word_start = before_cursor
            .rfind(|c: char| c.is_whitespace() || c == ';' || c == '|' || c == '&')
            .map(|i| i + 1)
            .unwrap_or(0);

        let current_word = before_cursor[word_start..].to_string();
        (current_word, word_start)
    }

    fn is_in_quotes(line: &str, cursor_pos: usize) -> bool {
        let before_cursor = &line[..cursor_pos.min(line.len())];
        let single_quotes = before_cursor.matches('\'').count();
        let double_quotes = before_cursor.matches('"').count();

        (single_quotes % 2 == 1) || (double_quotes % 2 == 1)
    }

    /// 是否是命令位置（第一个单词）
    pub fn is_command_position(&self) -> bool {
        self.word_start == 0 || {
            let before_word = self.full_line[..self.word_start].trim_end();
            before_word.is_empty()
                || before_word.ends_with(';')
                || before_word.ends_with('|')
                || before_word.ends_with("&&")
                || before_word.ends_with("||")
        }
    }

    /// 是否看起来像路径
    pub fn looks_like_path(&self) -> bool {
        self.current_word.starts_with('/')
            || self.current_word.starts_with('.')
            || self.current_word.starts_with('~')
            || self.current_word.contains('/')
    }

    /// 是否是环境变量
    pub fn looks_like_env_var(&self) -> bool {
        self.current_word.starts_with('$')
    }
}

/// 系统命令补全源
pub struct CommandSource {
    commands: Vec<String>,
    builtins: Vec<String>,
}

impl CommandSource {
    pub fn new() -> Self {
        let builtins = vec![
            "cd", "echo", "exit", "export", "alias", "unalias",
            "source", ".", "pwd", "history", "jobs", "fg", "bg",
            "kill", "wait", "trap", "set", "unset", "shift",
            "read", "exec", "eval", "test", "[", "true", "false",
        ].into_iter().map(String::from).collect();

        Self {
            commands: Self::discover_commands(),
            builtins,
        }
    }

    fn discover_commands() -> Vec<String> {
        let mut commands = HashSet::new();

        // 从PATH中查找命令
        if let Ok(path) = std::env::var("PATH") {
            for dir in path.split(':') {
                if let Ok(entries) = std::fs::read_dir(dir) {
                    for entry in entries.flatten() {
                        if let Ok(file_type) = entry.file_type() {
                            if file_type.is_file() || file_type.is_symlink() {
                                if let Some(name) = entry.file_name().to_str() {
                                    commands.insert(name.to_string());
                                }
                            }
                        }
                    }
                }
            }
        }

        let mut result: Vec<_> = commands.into_iter().collect();
        result.sort();
        result
    }

    /// 刷新命令列表
    pub fn refresh(&mut self) {
        self.commands = Self::discover_commands();
    }
}

impl Default for CommandSource {
    fn default() -> Self {
        Self::new()
    }
}

impl CompletionProvider for CommandSource {
    fn get_completions(&self, input: &str, context: &CompletionContext) -> Vec<Completion> {
        if !context.is_command_position() {
            return Vec::new();
        }

        let mut completions = Vec::new();

        // 内置命令
        for cmd in &self.builtins {
            if cmd.starts_with(input) {
                completions.push(
                    Completion::new(cmd.clone(), CompletionKind::Builtin, CompletionSource::System)
                        .with_description("shell builtin")
                        .with_score(CompletionKind::Builtin.base_priority())
                );
            }
        }

        // 系统命令
        for cmd in &self.commands {
            if cmd.starts_with(input) {
                completions.push(
                    Completion::new(cmd.clone(), CompletionKind::Command, CompletionSource::System)
                        .with_score(CompletionKind::Command.base_priority())
                );
            }
        }

        completions
    }

    fn name(&self) -> &'static str {
        "commands"
    }
}

/// 历史命令补全源
pub struct HistorySource {
    history: Vec<String>,
    max_entries: usize,
}

impl HistorySource {
    pub fn new(max_entries: usize) -> Self {
        Self {
            history: Vec::new(),
            max_entries,
        }
    }

    /// 添加历史记录
    pub fn add(&mut self, command: &str) {
        let command = command.trim().to_string();
        if command.is_empty() {
            return;
        }

        // 移除重复项
        self.history.retain(|h| h != &command);

        // 添加到开头
        self.history.insert(0, command);

        // 限制大小
        if self.history.len() > self.max_entries {
            self.history.truncate(self.max_entries);
        }
    }

    /// 加载历史文件
    pub fn load_from_file(&mut self, path: &std::path::Path) {
        if let Ok(content) = std::fs::read_to_string(path) {
            for line in content.lines().rev() {
                let line = line.trim();
                if !line.is_empty() && !self.history.contains(&line.to_string()) {
                    self.history.push(line.to_string());
                    if self.history.len() >= self.max_entries {
                        break;
                    }
                }
            }
        }
    }
}

impl Default for HistorySource {
    fn default() -> Self {
        Self::new(1000)
    }
}

impl CompletionProvider for HistorySource {
    fn get_completions(&self, input: &str, _context: &CompletionContext) -> Vec<Completion> {
        let mut completions = Vec::new();
        let mut seen = HashSet::new();

        for (i, cmd) in self.history.iter().enumerate() {
            if cmd.starts_with(input) && !seen.contains(cmd) {
                seen.insert(cmd.clone());
                completions.push(
                    Completion::new(cmd.clone(), CompletionKind::History, CompletionSource::History)
                        .with_score(CompletionKind::History.base_priority() - i as i32)
                );
            }
        }

        completions
    }

    fn name(&self) -> &'static str {
        "history"
    }
}

/// 文件系统补全源
pub struct FileSystemSource {
    show_hidden: bool,
}

impl FileSystemSource {
    pub fn new(show_hidden: bool) -> Self {
        Self { show_hidden }
    }

    fn expand_tilde(path: &str) -> PathBuf {
        if let Some(stripped) = path.strip_prefix('~') {
            if let Some(home) = dirs::home_dir() {
                return home.join(stripped.trim_start_matches('/'));
            }
        }
        PathBuf::from(path)
    }
}

impl Default for FileSystemSource {
    fn default() -> Self {
        Self::new(false)
    }
}

impl CompletionProvider for FileSystemSource {
    fn get_completions(&self, input: &str, context: &CompletionContext) -> Vec<Completion> {
        if !context.looks_like_path() && !input.is_empty() && context.is_command_position() {
            return Vec::new();
        }

        let mut completions = Vec::new();

        // 解析路径
        let expanded = Self::expand_tilde(input);
        let (dir, prefix) = if expanded.is_dir() && input.ends_with('/') {
            (expanded.clone(), String::new())
        } else {
            let parent = expanded.parent().unwrap_or(&context.cwd);
            let prefix = expanded
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_string();
            (parent.to_path_buf(), prefix)
        };

        // 读取目录
        if let Ok(entries) = std::fs::read_dir(&dir) {
            for entry in entries.flatten() {
                if let Some(name) = entry.file_name().to_str() {
                    // 跳过隐藏文件（除非显式请求）
                    if name.starts_with('.') && !self.show_hidden && !prefix.starts_with('.') {
                        continue;
                    }

                    if name.starts_with(&prefix) {
                        let is_dir = entry.file_type().map(|t| t.is_dir()).unwrap_or(false);
                        let kind = if is_dir {
                            CompletionKind::Directory
                        } else {
                            CompletionKind::File
                        };

                        // 构建完整路径
                        let full_path = if input.contains('/') {
                            let base = &input[..input.rfind('/').unwrap() + 1];
                            format!("{}{}{}", base, name, if is_dir { "/" } else { "" })
                        } else {
                            format!("{}{}", name, if is_dir { "/" } else { "" })
                        };

                        completions.push(
                            Completion::new(full_path, kind, CompletionSource::FileSystem)
                                .with_display(name)
                                .with_score(kind.base_priority())
                        );
                    }
                }
            }
        }

        completions
    }

    fn name(&self) -> &'static str {
        "filesystem"
    }
}

/// 环境变量补全源
pub struct EnvVarSource;

impl CompletionProvider for EnvVarSource {
    fn get_completions(&self, input: &str, context: &CompletionContext) -> Vec<Completion> {
        if !context.looks_like_env_var() {
            return Vec::new();
        }

        let prefix = input.trim_start_matches('$');
        let mut completions = Vec::new();

        for (key, value) in std::env::vars() {
            if key.starts_with(prefix) {
                completions.push(
                    Completion::new(
                        format!("${}", key),
                        CompletionKind::EnvVar,
                        CompletionSource::System
                    )
                    .with_description(&value[..value.len().min(50)])
                    .with_score(CompletionKind::EnvVar.base_priority())
                );
            }
        }

        completions
    }

    fn name(&self) -> &'static str {
        "envvars"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_completion_context() {
        let ctx = CompletionContext::new("git sta", 7);
        assert_eq!(ctx.current_word, "sta");
        assert_eq!(ctx.word_start, 4);
        assert!(!ctx.is_command_position());
    }

    #[test]
    fn test_completion_context_command_position() {
        let ctx = CompletionContext::new("gi", 2);
        assert_eq!(ctx.current_word, "gi");
        assert!(ctx.is_command_position());
    }

    #[test]
    fn test_completion_context_after_pipe() {
        let ctx = CompletionContext::new("ls | gr", 7);
        assert_eq!(ctx.current_word, "gr");
        assert!(ctx.is_command_position());
    }

    #[test]
    fn test_history_source() {
        let mut source = HistorySource::new(10);
        source.add("git status");
        source.add("git commit");
        source.add("git status"); // duplicate

        assert_eq!(source.history.len(), 2);
        assert_eq!(source.history[0], "git status");
    }

    #[test]
    fn test_command_source() {
        let source = CommandSource::new();
        let ctx = CompletionContext::new("ec", 2);
        let completions = source.get_completions("ec", &ctx);

        // Should include "echo" builtin
        assert!(completions.iter().any(|c| c.text == "echo"));
    }
}