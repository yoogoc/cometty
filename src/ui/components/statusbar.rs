//! 状态栏组件
//! 显示当前状态、光标位置、编码等信息

use super::super::theme::{Theme, Color};

/// 状态栏组件
#[derive(Clone, Debug)]
pub struct Statusbar {
    /// 左侧区域项目
    left_items: Vec<StatusItem>,
    /// 中间区域项目
    center_items: Vec<StatusItem>,
    /// 右侧区域项目
    right_items: Vec<StatusItem>,
    /// 高度（像素）
    height: f32,
    /// 是否可见
    visible: bool,
}

/// 状态项
#[derive(Clone, Debug)]
pub struct StatusItem {
    /// 项目ID
    pub id: String,
    /// 显示文本
    pub text: String,
    /// 图标（可选）
    pub icon: Option<String>,
    /// 工具提示
    pub tooltip: Option<String>,
    /// 是否可点击
    pub clickable: bool,
    /// 优先级（越高越重要，空间不足时保留高优先级项）
    pub priority: i32,
}

impl StatusItem {
    pub fn new(id: &str, text: &str) -> Self {
        Self {
            id: id.to_string(),
            text: text.to_string(),
            icon: None,
            tooltip: None,
            clickable: false,
            priority: 0,
        }
    }

    pub fn with_icon(mut self, icon: &str) -> Self {
        self.icon = Some(icon.to_string());
        self
    }

    pub fn with_tooltip(mut self, tooltip: &str) -> Self {
        self.tooltip = Some(tooltip.to_string());
        self
    }

    pub fn clickable(mut self) -> Self {
        self.clickable = true;
        self
    }

    pub fn with_priority(mut self, priority: i32) -> Self {
        self.priority = priority;
        self
    }
}

impl Statusbar {
    pub fn new() -> Self {
        Self {
            left_items: Vec::new(),
            center_items: Vec::new(),
            right_items: Vec::new(),
            height: 22.0,
            visible: true,
        }
    }

    /// 添加左侧项目
    pub fn add_left(&mut self, item: StatusItem) {
        self.left_items.push(item);
    }

    /// 添加中间项目
    pub fn add_center(&mut self, item: StatusItem) {
        self.center_items.push(item);
    }

    /// 添加右侧项目
    pub fn add_right(&mut self, item: StatusItem) {
        self.right_items.push(item);
    }

    /// 更新项目文本
    pub fn update(&mut self, id: &str, text: &str) {
        for item in self.left_items.iter_mut()
            .chain(self.center_items.iter_mut())
            .chain(self.right_items.iter_mut())
        {
            if item.id == id {
                item.text = text.to_string();
                return;
            }
        }
    }

    /// 移除项目
    pub fn remove(&mut self, id: &str) {
        self.left_items.retain(|i| i.id != id);
        self.center_items.retain(|i| i.id != id);
        self.right_items.retain(|i| i.id != id);
    }

    /// 清除所有项目
    pub fn clear(&mut self) {
        self.left_items.clear();
        self.center_items.clear();
        self.right_items.clear();
    }

    /// 设置可见性
    pub fn set_visible(&mut self, visible: bool) {
        self.visible = visible;
    }

    /// 是否可见
    pub fn is_visible(&self) -> bool {
        self.visible
    }

    /// 获取高度
    pub fn height(&self) -> f32 {
        if self.visible { self.height } else { 0.0 }
    }

    /// 设置高度
    pub fn set_height(&mut self, height: f32) {
        self.height = height;
    }

    /// 设置默认状态项
    pub fn setup_defaults(&mut self) {
        // 左侧：模式/分支
        self.add_left(
            StatusItem::new("mode", "NORMAL")
                .with_priority(100)
        );

        // 右侧：光标位置
        self.add_right(
            StatusItem::new("cursor", "Ln 1, Col 1")
                .with_priority(90)
        );

        // 右侧：编码
        self.add_right(
            StatusItem::new("encoding", "UTF-8")
                .with_priority(50)
        );

        // 右侧：Shell
        self.add_right(
            StatusItem::new("shell", "zsh")
                .with_priority(40)
        );
    }

    /// 更新光标位置显示
    pub fn update_cursor_position(&mut self, row: u16, col: u16) {
        self.update("cursor", &format!("Ln {}, Col {}", row + 1, col + 1));
    }

    /// 更新模式显示
    pub fn update_mode(&mut self, mode: &str) {
        self.update("mode", mode);
    }

    /// 渲染数据
    pub fn render_data(&self, theme: &Theme) -> StatusbarRenderData {
        StatusbarRenderData {
            left_items: self.left_items.clone(),
            center_items: self.center_items.clone(),
            right_items: self.right_items.clone(),
            height: self.height,
            visible: self.visible,
            bg_color: theme.ui.statusbar_bg,
            fg_color: theme.ui.statusbar_fg,
        }
    }
}

impl Default for Statusbar {
    fn default() -> Self {
        let mut statusbar = Self::new();
        statusbar.setup_defaults();
        statusbar
    }
}

/// 状态栏渲染数据
#[derive(Clone, Debug)]
pub struct StatusbarRenderData {
    pub left_items: Vec<StatusItem>,
    pub center_items: Vec<StatusItem>,
    pub right_items: Vec<StatusItem>,
    pub height: f32,
    pub visible: bool,
    pub bg_color: Color,
    pub fg_color: Color,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_statusbar_creation() {
        let statusbar = Statusbar::new();
        assert!(statusbar.is_visible());
        assert_eq!(statusbar.height(), 22.0);
    }

    #[test]
    fn test_statusbar_items() {
        let mut statusbar = Statusbar::new();
        statusbar.add_left(StatusItem::new("test", "Hello"));
        statusbar.add_right(StatusItem::new("pos", "1:1"));

        statusbar.update("test", "World");

        assert_eq!(statusbar.left_items[0].text, "World");
    }

    #[test]
    fn test_statusbar_defaults() {
        let statusbar = Statusbar::default();
        assert!(!statusbar.left_items.is_empty());
        assert!(!statusbar.right_items.is_empty());
    }

    #[test]
    fn test_cursor_position_update() {
        let mut statusbar = Statusbar::default();
        statusbar.update_cursor_position(10, 25);

        let cursor_item = statusbar.right_items.iter()
            .find(|i| i.id == "cursor")
            .unwrap();
        assert_eq!(cursor_item.text, "Ln 11, Col 26");
    }
}