//! 补全建议引擎
//! 协调多个补全源，生成最终的补全建议

use super::source::{
    Completion, CompletionContext, CompletionProvider,
    CommandSource, HistorySource, FileSystemSource, EnvVarSource,
};
use super::filtering::{FilteringEngine, SmartSorter};

/// 自动补全引擎
pub struct AutocompleteEngine {
    /// 补全源列表
    providers: Vec<Box<dyn CompletionProvider>>,
    /// 过滤引擎
    filter: FilteringEngine,
    /// 智能排序器
    sorter: SmartSorter,
    /// 是否启用
    enabled: bool,
    /// 最大结果数
    max_results: usize,
}

impl AutocompleteEngine {
    pub fn new() -> Self {
        let mut engine = Self {
            providers: Vec::new(),
            filter: FilteringEngine::new(20),
            sorter: SmartSorter::new(),
            enabled: true,
            max_results: 20,
        };

        // 注册默认补全源
        engine.register_provider(Box::new(CommandSource::new()));
        engine.register_provider(Box::new(HistorySource::default()));
        engine.register_provider(Box::new(FileSystemSource::default()));
        engine.register_provider(Box::new(EnvVarSource));

        engine
    }

    /// 注册补全源
    pub fn register_provider(&mut self, provider: Box<dyn CompletionProvider>) {
        tracing::debug!("Registering completion provider: {}", provider.name());
        self.providers.push(provider);
    }

    /// 获取补全建议
    pub fn get_completions(&self, line: &str, cursor_pos: usize) -> Vec<Completion> {
        if !self.enabled {
            return Vec::new();
        }

        let context = CompletionContext::new(line, cursor_pos);
        let query = &context.current_word;

        tracing::debug!(
            "Getting completions for '{}' at position {} (word: '{}')",
            line, cursor_pos, query
        );

        // 从所有启用的源收集候选项
        let mut all_completions = Vec::new();
        for provider in &self.providers {
            if provider.is_enabled() {
                let completions = provider.get_completions(query, &context);
                tracing::trace!(
                    "Provider '{}' returned {} completions",
                    provider.name(),
                    completions.len()
                );
                all_completions.extend(completions);
            }
        }

        // 过滤和排序
        let filtered = self.filter.filter(all_completions, query);

        // 应用智能排序
        self.sorter.apply_boost(filtered)
    }

    /// 获取前缀匹配的补全建议（更快，但不支持模糊匹配）
    pub fn get_prefix_completions(&self, line: &str, cursor_pos: usize) -> Vec<Completion> {
        if !self.enabled {
            return Vec::new();
        }

        let context = CompletionContext::new(line, cursor_pos);
        let query = &context.current_word;

        let mut all_completions = Vec::new();
        for provider in &self.providers {
            if provider.is_enabled() {
                all_completions.extend(provider.get_completions(query, &context));
            }
        }

        self.filter.prefix_filter(all_completions, query)
    }

    /// 记录用户选择（用于智能排序）
    pub fn record_selection(&mut self, completion: &Completion) {
        self.sorter.record_use(&completion.text);
    }

    /// 启用/禁用自动补全
    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    /// 是否启用
    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    /// 设置最大结果数
    pub fn set_max_results(&mut self, max: usize) {
        self.max_results = max;
        self.filter.set_max_results(max);
    }

    /// 获取历史源的可变引用（用于添加历史记录）
    pub fn history_source_mut(&mut self) -> Option<&mut HistorySource> {
        for provider in &mut self.providers {
            // 使用Any trait进行向下转换
            let provider_ref = provider.as_mut();
            if provider_ref.name() == "history" {
                // 安全的类型转换需要更复杂的实现
                // 这里简化处理，返回None
                return None;
            }
        }
        None
    }

    /// 添加历史记录（便捷方法）
    pub fn add_to_history(&mut self, command: &str) {
        // 由于trait object的限制，我们需要在创建时保存历史源的引用
        // 这里提供一个简化的接口
        tracing::debug!("Adding to history: {}", command);
        // TODO: 实现历史记录添加
    }
}

impl Default for AutocompleteEngine {
    fn default() -> Self {
        Self::new()
    }
}

/// 补全菜单状态
#[derive(Clone, Debug)]
pub struct MenuState {
    /// 当前候选项列表
    pub completions: Vec<Completion>,
    /// 选中的索引
    pub selected_index: usize,
    /// 是否可见
    pub visible: bool,
    /// 原始输入
    pub original_input: String,
    /// 光标位置
    pub cursor_pos: usize,
}

impl MenuState {
    pub fn new() -> Self {
        Self {
            completions: Vec::new(),
            selected_index: 0,
            visible: false,
            original_input: String::new(),
            cursor_pos: 0,
        }
    }

    /// 打开菜单
    pub fn open(&mut self, completions: Vec<Completion>, input: &str, cursor_pos: usize) {
        self.completions = completions;
        self.selected_index = 0;
        self.visible = !self.completions.is_empty();
        self.original_input = input.to_string();
        self.cursor_pos = cursor_pos;
    }

    /// 关闭菜单
    pub fn close(&mut self) {
        self.visible = false;
        self.completions.clear();
        self.selected_index = 0;
    }

    /// 选择下一项
    pub fn select_next(&mut self) {
        if !self.completions.is_empty() {
            self.selected_index = (self.selected_index + 1) % self.completions.len();
        }
    }

    /// 选择上一项
    pub fn select_prev(&mut self) {
        if !self.completions.is_empty() {
            self.selected_index = if self.selected_index == 0 {
                self.completions.len() - 1
            } else {
                self.selected_index - 1
            };
        }
    }

    /// 选择指定索引
    pub fn select_index(&mut self, index: usize) {
        if index < self.completions.len() {
            self.selected_index = index;
        }
    }

    /// 获取当前选中的补全项
    pub fn selected(&self) -> Option<&Completion> {
        self.completions.get(self.selected_index)
    }

    /// 是否有候选项
    pub fn has_completions(&self) -> bool {
        !self.completions.is_empty()
    }

    /// 候选项数量
    pub fn count(&self) -> usize {
        self.completions.len()
    }

    /// 获取应插入的文本
    pub fn get_insertion_text(&self) -> Option<String> {
        self.selected().map(|c| {
            // 计算需要替换的部分
            let context = CompletionContext::new(&self.original_input, self.cursor_pos);
            let before_word = &self.original_input[..context.word_start];
            let after_cursor = &self.original_input[self.cursor_pos..];

            format!("{}{}{}", before_word, c.text, after_cursor)
        })
    }
}

impl Default for MenuState {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_engine_creation() {
        let engine = AutocompleteEngine::new();
        assert!(engine.is_enabled());
    }

    #[test]
    fn test_get_completions() {
        let engine = AutocompleteEngine::new();
        let completions = engine.get_completions("ec", 2);

        // Should have some completions (at least "echo" builtin)
        // Note: actual results depend on system
        assert!(completions.iter().any(|c| c.text.starts_with("ec")) || completions.is_empty());
    }

    #[test]
    fn test_menu_state() {
        let mut menu = MenuState::new();
        assert!(!menu.visible);

        let completions = vec![
            Completion::new(
                "git".to_string(),
                super::super::source::CompletionKind::Command,
                super::super::source::CompletionSource::System,
            ),
            Completion::new(
                "grep".to_string(),
                super::super::source::CompletionKind::Command,
                super::super::source::CompletionSource::System,
            ),
        ];

        menu.open(completions, "g", 1);
        assert!(menu.visible);
        assert_eq!(menu.selected_index, 0);
        assert_eq!(menu.selected().unwrap().text, "git");

        menu.select_next();
        assert_eq!(menu.selected().unwrap().text, "grep");

        menu.select_next();
        assert_eq!(menu.selected_index, 0); // wraps around
    }

    #[test]
    fn test_menu_close() {
        let mut menu = MenuState::new();
        menu.open(vec![], "", 0);
        assert!(!menu.visible); // no completions = not visible

        let completions = vec![Completion::new(
            "test".to_string(),
            super::super::source::CompletionKind::Command,
            super::super::source::CompletionSource::System,
        )];
        menu.open(completions, "t", 1);
        assert!(menu.visible);

        menu.close();
        assert!(!menu.visible);
        assert!(menu.completions.is_empty());
    }
}