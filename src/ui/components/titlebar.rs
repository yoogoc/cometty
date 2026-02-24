//! 标题栏组件
//! 显示窗口标题、标签页和窗口控制按钮

use super::super::theme::{Theme, Color};

/// 标题栏组件
#[derive(Clone, Debug)]
pub struct Titlebar {
    /// 窗口标题
    title: String,
    /// 标签页列表
    tabs: Vec<Tab>,
    /// 当前激活的标签索引
    active_tab: usize,
    /// 是否显示标签页
    show_tabs: bool,
    /// 高度（像素）
    height: f32,
}

/// 标签页
#[derive(Clone, Debug)]
pub struct Tab {
    /// 标签标题
    pub title: String,
    /// 是否已修改（显示标记）
    pub modified: bool,
    /// 关联的Pane ID
    pub pane_id: Option<u64>,
}

impl Tab {
    pub fn new(title: &str) -> Self {
        Self {
            title: title.to_string(),
            modified: false,
            pane_id: None,
        }
    }

    pub fn with_pane_id(mut self, id: u64) -> Self {
        self.pane_id = Some(id);
        self
    }
}

impl Titlebar {
    pub fn new() -> Self {
        Self {
            title: "Cometty".to_string(),
            tabs: Vec::new(),
            active_tab: 0,
            show_tabs: true,
            height: 28.0,
        }
    }

    /// 设置窗口标题
    pub fn set_title(&mut self, title: &str) {
        self.title = title.to_string();
    }

    /// 获取窗口标题
    pub fn title(&self) -> &str {
        &self.title
    }

    /// 添加标签页
    pub fn add_tab(&mut self, tab: Tab) {
        self.tabs.push(tab);
    }

    /// 移除标签页
    pub fn remove_tab(&mut self, index: usize) -> Option<Tab> {
        if index < self.tabs.len() {
            let tab = self.tabs.remove(index);
            if self.active_tab >= self.tabs.len() && !self.tabs.is_empty() {
                self.active_tab = self.tabs.len() - 1;
            }
            Some(tab)
        } else {
            None
        }
    }

    /// 设置活动标签
    pub fn set_active_tab(&mut self, index: usize) {
        if index < self.tabs.len() {
            self.active_tab = index;
        }
    }

    /// 获取活动标签索引
    pub fn active_tab(&self) -> usize {
        self.active_tab
    }

    /// 获取标签列表
    pub fn tabs(&self) -> &[Tab] {
        &self.tabs
    }

    /// 标签数量
    pub fn tab_count(&self) -> usize {
        self.tabs.len()
    }

    /// 设置是否显示标签
    pub fn set_show_tabs(&mut self, show: bool) {
        self.show_tabs = show;
    }

    /// 获取高度
    pub fn height(&self) -> f32 {
        self.height
    }

    /// 设置高度
    pub fn set_height(&mut self, height: f32) {
        self.height = height;
    }

    /// 渲染数据（用于GPUI渲染）
    pub fn render_data(&self, theme: &Theme) -> TitlebarRenderData {
        let tabs: Vec<TabRenderData> = self.tabs.iter().enumerate().map(|(i, tab)| {
            TabRenderData {
                title: tab.title.clone(),
                is_active: i == self.active_tab,
                modified: tab.modified,
            }
        }).collect();

        TitlebarRenderData {
            title: self.title.clone(),
            tabs,
            show_tabs: self.show_tabs,
            height: self.height,
            bg_color: theme.ui.titlebar_bg,
            fg_color: theme.ui.titlebar_fg,
            border_color: theme.ui.border,
        }
    }
}

impl Default for Titlebar {
    fn default() -> Self {
        Self::new()
    }
}

/// 标题栏渲染数据
#[derive(Clone, Debug)]
pub struct TitlebarRenderData {
    pub title: String,
    pub tabs: Vec<TabRenderData>,
    pub show_tabs: bool,
    pub height: f32,
    pub bg_color: Color,
    pub fg_color: Color,
    pub border_color: Color,
}

/// 标签渲染数据
#[derive(Clone, Debug)]
pub struct TabRenderData {
    pub title: String,
    pub is_active: bool,
    pub modified: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_titlebar_creation() {
        let titlebar = Titlebar::new();
        assert_eq!(titlebar.title(), "Cometty");
        assert_eq!(titlebar.tab_count(), 0);
    }

    #[test]
    fn test_add_remove_tabs() {
        let mut titlebar = Titlebar::new();
        titlebar.add_tab(Tab::new("Shell 1"));
        titlebar.add_tab(Tab::new("Shell 2"));

        assert_eq!(titlebar.tab_count(), 2);

        titlebar.remove_tab(0);
        assert_eq!(titlebar.tab_count(), 1);
        assert_eq!(titlebar.tabs()[0].title, "Shell 2");
    }

    #[test]
    fn test_active_tab() {
        let mut titlebar = Titlebar::new();
        titlebar.add_tab(Tab::new("Tab 1"));
        titlebar.add_tab(Tab::new("Tab 2"));

        titlebar.set_active_tab(1);
        assert_eq!(titlebar.active_tab(), 1);

        // 移除活动标签后应自动调整
        titlebar.remove_tab(1);
        assert_eq!(titlebar.active_tab(), 0);
    }
}