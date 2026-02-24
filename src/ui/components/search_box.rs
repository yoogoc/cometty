//! 搜索框组件
//! 提供终端内容搜索功能

use super::super::theme::{Theme, Color};

/// 搜索框组件
#[derive(Clone, Debug)]
pub struct SearchBox {
    /// 搜索文本
    query: String,
    /// 光标位置
    cursor_pos: usize,
    /// 是否可见
    visible: bool,
    /// 搜索选项
    options: SearchOptions,
    /// 匹配结果数量
    match_count: usize,
    /// 当前匹配索引
    current_match: usize,
}

/// 搜索选项
#[derive(Clone, Debug, Default)]
pub struct SearchOptions {
    /// 区分大小写
    pub case_sensitive: bool,
    /// 使用正则表达式
    pub use_regex: bool,
    /// 全词匹配
    pub whole_word: bool,
}

/// 搜索匹配结果
#[derive(Clone, Debug)]
pub struct SearchMatch {
    /// 行号
    pub row: usize,
    /// 列起始位置
    pub col_start: usize,
    /// 列结束位置
    pub col_end: usize,
}

impl SearchBox {
    pub fn new() -> Self {
        Self {
            query: String::new(),
            cursor_pos: 0,
            visible: false,
            options: SearchOptions::default(),
            match_count: 0,
            current_match: 0,
        }
    }

    pub fn open(&mut self) {
        self.visible = true;
    }

    pub fn close(&mut self) {
        self.visible = false;
        self.query.clear();
        self.cursor_pos = 0;
    }

    pub fn is_visible(&self) -> bool {
        self.visible
    }

    pub fn query(&self) -> &str {
        &self.query
    }

    pub fn set_query(&mut self, query: &str) {
        self.query = query.to_string();
        self.cursor_pos = self.query.len();
    }

    pub fn insert_char(&mut self, c: char) {
        self.query.insert(self.cursor_pos, c);
        self.cursor_pos += c.len_utf8();
    }

    pub fn backspace(&mut self) {
        if self.cursor_pos > 0 {
            let prev = self.query[..self.cursor_pos]
                .char_indices()
                .last()
                .map(|(i, _)| i)
                .unwrap_or(0);
            self.query.remove(prev);
            self.cursor_pos = prev;
        }
    }

    pub fn set_match_count(&mut self, count: usize) {
        self.match_count = count;
        if self.current_match >= count && count > 0 {
            self.current_match = count - 1;
        }
    }

    pub fn next_match(&mut self) {
        if self.match_count > 0 {
            self.current_match = (self.current_match + 1) % self.match_count;
        }
    }

    pub fn prev_match(&mut self) {
        if self.match_count > 0 {
            self.current_match = if self.current_match == 0 {
                self.match_count - 1
            } else {
                self.current_match - 1
            };
        }
    }

    pub fn render_data(&self, theme: &Theme) -> SearchBoxRenderData {
        SearchBoxRenderData {
            query: self.query.clone(),
            cursor_pos: self.cursor_pos,
            visible: self.visible,
            case_sensitive: self.options.case_sensitive,
            use_regex: self.options.use_regex,
            match_info: if self.match_count > 0 {
                format!("{}/{}", self.current_match + 1, self.match_count)
            } else {
                String::new()
            },
            bg_color: theme.ui.menu_bg,
            fg_color: theme.ui.foreground,
            border_color: theme.ui.border,
        }
    }
}

impl Default for SearchBox {
    fn default() -> Self {
        Self::new()
    }
}

/// 搜索框渲染数据
#[derive(Clone, Debug)]
pub struct SearchBoxRenderData {
    pub query: String,
    pub cursor_pos: usize,
    pub visible: bool,
    pub case_sensitive: bool,
    pub use_regex: bool,
    pub match_info: String,
    pub bg_color: Color,
    pub fg_color: Color,
    pub border_color: Color,
}

/// 搜索引擎
pub struct SearchEngine {
    regex: Option<regex::Regex>,
    last_pattern: String,
}

impl SearchEngine {
    pub fn new() -> Self {
        Self {
            regex: None,
            last_pattern: String::new(),
        }
    }

    pub fn compile(&mut self, pattern: &str, options: &SearchOptions) -> bool {
        if pattern == self.last_pattern {
            return self.regex.is_some();
        }
        self.last_pattern = pattern.to_string();

        let pattern = if options.use_regex {
            pattern.to_string()
        } else {
            regex::escape(pattern)
        };

        let regex = regex::RegexBuilder::new(&pattern)
            .case_insensitive(!options.case_sensitive)
            .build();

        self.regex = regex.ok();
        self.regex.is_some()
    }

    pub fn search(&self, text: &str) -> Vec<(usize, usize)> {
        let mut matches = Vec::new();
        if let Some(ref regex) = self.regex {
            for m in regex.find_iter(text) {
                matches.push((m.start(), m.end()));
            }
        }
        matches
    }
}

impl Default for SearchEngine {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_search_box_input() {
        let mut search = SearchBox::new();
        search.open();
        search.insert_char('h');
        search.insert_char('i');
        assert_eq!(search.query(), "hi");
    }

    #[test]
    fn test_search_engine() {
        let mut engine = SearchEngine::new();
        engine.compile("hello", &SearchOptions::default());
        let matches = engine.search("hello world hello");
        assert_eq!(matches.len(), 2);
    }
}