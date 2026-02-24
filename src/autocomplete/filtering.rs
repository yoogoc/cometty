//! 过滤和排序算法
//! 实现模糊匹配和智能排序

use fuzzy_matcher::FuzzyMatcher;
use fuzzy_matcher::skim::SkimMatcherV2;

use super::source::Completion;

/// 过滤引擎
pub struct FilteringEngine {
    matcher: SkimMatcherV2,
    max_results: usize,
}

impl FilteringEngine {
    pub fn new(max_results: usize) -> Self {
        Self {
            matcher: SkimMatcherV2::default(),
            max_results,
        }
    }

    /// 过滤和排序补全候选项
    pub fn filter(&self, candidates: Vec<Completion>, query: &str) -> Vec<Completion> {
        if query.is_empty() {
            return self.sort_and_limit(candidates);
        }

        let mut scored: Vec<(Completion, i64)> = candidates
            .into_iter()
            .filter_map(|c| {
                // 使用模糊匹配计算分数
                self.matcher
                    .fuzzy_match(&c.text, query)
                    .map(|score| (c, score))
            })
            .collect();

        // 按分数排序（模糊匹配分数 + 类型优先级）
        scored.sort_by(|a, b| {
            let score_a = a.1 + a.0.score as i64;
            let score_b = b.1 + b.0.score as i64;
            score_b.cmp(&score_a)
        });

        scored
            .into_iter()
            .take(self.max_results)
            .map(|(c, _)| c)
            .collect()
    }

    /// 仅排序和限制数量（不过滤）
    fn sort_and_limit(&self, mut candidates: Vec<Completion>) -> Vec<Completion> {
        candidates.sort_by(|a, b| b.score.cmp(&a.score));
        candidates.truncate(self.max_results);
        candidates
    }

    /// 精确前缀匹配
    pub fn prefix_filter(&self, candidates: Vec<Completion>, prefix: &str) -> Vec<Completion> {
        let mut filtered: Vec<_> = candidates
            .into_iter()
            .filter(|c| c.text.starts_with(prefix))
            .collect();

        filtered.sort_by(|a, b| {
            // 优先短的匹配
            let len_cmp = a.text.len().cmp(&b.text.len());
            if len_cmp != std::cmp::Ordering::Equal {
                return len_cmp;
            }
            // 然后按分数
            b.score.cmp(&a.score)
        });

        filtered.truncate(self.max_results);
        filtered
    }

    /// 设置最大结果数
    pub fn set_max_results(&mut self, max: usize) {
        self.max_results = max;
    }
}

impl Default for FilteringEngine {
    fn default() -> Self {
        Self::new(20)
    }
}

/// 匹配高亮信息
#[derive(Clone, Debug)]
pub struct MatchHighlight {
    /// 匹配的字符位置
    pub positions: Vec<usize>,
}

impl MatchHighlight {
    /// 计算查询在文本中的匹配位置
    pub fn compute(text: &str, query: &str) -> Self {
        let mut positions = Vec::new();
        let text_lower = text.to_lowercase();
        let query_lower = query.to_lowercase();

        let mut text_idx = 0;
        for query_char in query_lower.chars() {
            while text_idx < text_lower.len() {
                if text_lower[text_idx..].starts_with(query_char) {
                    positions.push(text_idx);
                    text_idx += query_char.len_utf8();
                    break;
                }
                text_idx += 1;
            }
        }

        Self { positions }
    }

    /// 将文本分割为高亮和非高亮部分
    pub fn split_text<'a>(&self, text: &'a str) -> Vec<(&'a str, bool)> {
        let mut result = Vec::new();
        let mut last_end = 0;

        for &pos in &self.positions {
            if pos > last_end {
                result.push((&text[last_end..pos], false));
            }
            let char_len = text[pos..].chars().next().map(|c| c.len_utf8()).unwrap_or(1);
            result.push((&text[pos..pos + char_len], true));
            last_end = pos + char_len;
        }

        if last_end < text.len() {
            result.push((&text[last_end..], false));
        }

        result
    }
}

/// 智能排序器
pub struct SmartSorter {
    /// 最近使用的项目
    recent_items: Vec<String>,
    /// 使用频率
    frequency: std::collections::HashMap<String, u32>,
}

impl SmartSorter {
    pub fn new() -> Self {
        Self {
            recent_items: Vec::new(),
            frequency: std::collections::HashMap::new(),
        }
    }

    /// 记录使用
    pub fn record_use(&mut self, item: &str) {
        let item = item.to_string();

        // 更新频率
        *self.frequency.entry(item.clone()).or_insert(0) += 1;

        // 更新最近使用
        self.recent_items.retain(|i| i != &item);
        self.recent_items.insert(0, item);

        // 限制大小
        if self.recent_items.len() > 100 {
            self.recent_items.truncate(100);
        }
    }

    /// 获取项目的智能分数加成
    pub fn get_boost(&self, item: &str) -> i32 {
        let mut boost = 0;

        // 最近使用加成
        if let Some(pos) = self.recent_items.iter().position(|i| i == item) {
            boost += (100 - pos as i32).max(0);
        }

        // 频率加成
        if let Some(&freq) = self.frequency.get(item) {
            boost += (freq as i32).min(50);
        }

        boost
    }

    /// 应用智能排序
    pub fn apply_boost(&self, mut completions: Vec<Completion>) -> Vec<Completion> {
        for c in &mut completions {
            c.score += self.get_boost(&c.text);
        }
        completions.sort_by(|a, b| b.score.cmp(&a.score));
        completions
    }
}

impl Default for SmartSorter {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::autocomplete::source::{CompletionKind, CompletionSource};

    fn make_completion(text: &str, score: i32) -> Completion {
        Completion::new(text.to_string(), CompletionKind::Command, CompletionSource::System)
            .with_score(score)
    }

    #[test]
    fn test_prefix_filter() {
        let engine = FilteringEngine::new(10);
        let candidates = vec![
            make_completion("git", 70),
            make_completion("grep", 70),
            make_completion("gzip", 70),
            make_completion("cat", 70),
        ];

        let filtered = engine.prefix_filter(candidates, "g");
        assert_eq!(filtered.len(), 3);
        assert!(filtered.iter().all(|c| c.text.starts_with('g')));
    }

    #[test]
    fn test_fuzzy_filter() {
        let engine = FilteringEngine::new(10);
        let candidates = vec![
            make_completion("git-status", 70),
            make_completion("git-commit", 70),
            make_completion("grep", 70),
        ];

        let filtered = engine.filter(candidates, "gits");
        assert!(!filtered.is_empty());
        assert_eq!(filtered[0].text, "git-status");
    }

    #[test]
    fn test_match_highlight() {
        let highlight = MatchHighlight::compute("git-status", "gits");
        assert_eq!(highlight.positions.len(), 4);

        let parts = highlight.split_text("git-status");
        assert!(!parts.is_empty());
    }

    #[test]
    fn test_smart_sorter() {
        let mut sorter = SmartSorter::new();
        sorter.record_use("git");
        sorter.record_use("grep");
        sorter.record_use("git"); // git is most recent AND more frequent

        assert!(sorter.get_boost("git") > sorter.get_boost("grep"));
        assert!(sorter.get_boost("grep") > sorter.get_boost("unknown"));
    }
}