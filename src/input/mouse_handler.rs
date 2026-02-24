//! 鼠标事件处理
//! 处理点击、拖拽、滚轮等鼠标事件

use crate::pane::{PaneTree, PaneId, Rect};

/// 鼠标按钮
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
}

/// 鼠标事件类型
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MouseEventType {
    Press,
    Release,
    Move,
    Drag,
}

/// 鼠标事件
#[derive(Clone, Debug)]
pub struct MouseEvent {
    pub x: f32,
    pub y: f32,
    pub button: Option<MouseButton>,
    pub event_type: MouseEventType,
    pub modifiers: MouseModifiers,
}

/// 鼠标修饰键
#[derive(Clone, Copy, Debug, Default)]
pub struct MouseModifiers {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
}

/// 滚轮事件
#[derive(Clone, Debug)]
pub struct ScrollEvent {
    pub x: f32,
    pub y: f32,
    pub delta_x: f32,
    pub delta_y: f32,
    pub modifiers: MouseModifiers,
}

/// 鼠标处理结果
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MouseResult {
    /// 已处理
    Handled,
    /// 未处理
    Ignored,
    /// 需要重绘
    NeedsRedraw,
    /// 焦点变化
    FocusChanged(PaneId),
    /// 开始选择
    SelectionStarted,
    /// 选择更新
    SelectionUpdated,
    /// 选择完成
    SelectionEnded,
}

/// 选择状态
#[derive(Clone, Debug, Default)]
pub struct Selection {
    /// 起始位置（行，列）
    pub start: Option<(usize, usize)>,
    /// 结束位置（行，列）
    pub end: Option<(usize, usize)>,
    /// 是否正在选择
    pub selecting: bool,
}

impl Selection {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn start_selection(&mut self, row: usize, col: usize) {
        self.start = Some((row, col));
        self.end = Some((row, col));
        self.selecting = true;
    }

    pub fn update_selection(&mut self, row: usize, col: usize) {
        if self.selecting {
            self.end = Some((row, col));
        }
    }

    pub fn end_selection(&mut self) {
        self.selecting = false;
    }

    pub fn clear(&mut self) {
        self.start = None;
        self.end = None;
        self.selecting = false;
    }

    pub fn is_active(&self) -> bool {
        self.start.is_some() && self.end.is_some()
    }

    /// 获取规范化的选择范围（确保start在end之前）
    pub fn normalized(&self) -> Option<((usize, usize), (usize, usize))> {
        match (self.start, self.end) {
            (Some(start), Some(end)) => {
                if start.0 < end.0 || (start.0 == end.0 && start.1 <= end.1) {
                    Some((start, end))
                } else {
                    Some((end, start))
                }
            }
            _ => None,
        }
    }
}

/// 鼠标处理器
pub struct MouseHandler {
    /// 当前选择状态
    selection: Selection,
    /// 上次点击时间（用于双击检测）
    last_click_time: std::time::Instant,
    /// 上次点击位置
    last_click_pos: (f32, f32),
    /// 点击计数（单击、双击、三击）
    click_count: u8,
    /// 字符宽度
    char_width: f32,
    /// 字符高度
    char_height: f32,
}

impl MouseHandler {
    pub fn new(char_width: f32, char_height: f32) -> Self {
        Self {
            selection: Selection::new(),
            last_click_time: std::time::Instant::now(),
            last_click_pos: (0.0, 0.0),
            click_count: 0,
            char_width,
            char_height,
        }
    }

    /// 设置字符尺寸
    pub fn set_char_size(&mut self, width: f32, height: f32) {
        self.char_width = width;
        self.char_height = height;
    }

    /// 将像素坐标转换为字符坐标
    pub fn pixel_to_char(&self, x: f32, y: f32, pane_rect: &Rect) -> (usize, usize) {
        let rel_x = (x - pane_rect.x).max(0.0);
        let rel_y = (y - pane_rect.y).max(0.0);

        let col = (rel_x / self.char_width) as usize;
        let row = (rel_y / self.char_height) as usize;

        (row, col)
    }

    /// 处理鼠标事件
    pub fn handle_mouse_event(
        &mut self,
        event: &MouseEvent,
        pane_tree: &mut PaneTree,
    ) -> MouseResult {
        match event.event_type {
            MouseEventType::Press => self.handle_press(event, pane_tree),
            MouseEventType::Release => self.handle_release(event, pane_tree),
            MouseEventType::Move => self.handle_move(event, pane_tree),
            MouseEventType::Drag => self.handle_drag(event, pane_tree),
        }
    }

    fn handle_press(&mut self, event: &MouseEvent, pane_tree: &mut PaneTree) -> MouseResult {
        // 检查是否点击了Pane
        if let Some(pane_id) = pane_tree.find_pane_at(event.x, event.y) {
            // 检测多击
            let now = std::time::Instant::now();
            let elapsed = now.duration_since(self.last_click_time);
            let distance = ((event.x - self.last_click_pos.0).powi(2)
                + (event.y - self.last_click_pos.1).powi(2))
            .sqrt();

            if elapsed.as_millis() < 500 && distance < 5.0 {
                self.click_count = (self.click_count % 3) + 1;
            } else {
                self.click_count = 1;
            }

            self.last_click_time = now;
            self.last_click_pos = (event.x, event.y);

            // 切换焦点
            let focus_changed = pane_tree.focused_pane_id() != Some(pane_id);
            if focus_changed {
                let _ = pane_tree.set_focus(pane_id);
            }

            // 左键开始选择
            if event.button == Some(MouseButton::Left) {
                if let Some(pane) = pane_tree.get_pane(pane_id) {
                    let (row, col) = self.pixel_to_char(event.x, event.y, pane.rect());

                    match self.click_count {
                        1 => {
                            // 单击：开始字符选择
                            self.selection.clear();
                            self.selection.start_selection(row, col);
                            return MouseResult::SelectionStarted;
                        }
                        2 => {
                            // 双击：选择单词
                            // TODO: 实现单词选择
                            return MouseResult::SelectionStarted;
                        }
                        3 => {
                            // 三击：选择整行
                            // TODO: 实现行选择
                            return MouseResult::SelectionStarted;
                        }
                        _ => {}
                    }
                }
            }

            if focus_changed {
                return MouseResult::FocusChanged(pane_id);
            }
        }

        MouseResult::Handled
    }

    fn handle_release(&mut self, _event: &MouseEvent, _pane_tree: &mut PaneTree) -> MouseResult {
        if self.selection.selecting {
            self.selection.end_selection();
            return MouseResult::SelectionEnded;
        }
        MouseResult::Handled
    }

    fn handle_move(&mut self, _event: &MouseEvent, _pane_tree: &mut PaneTree) -> MouseResult {
        // 普通移动不做处理
        MouseResult::Ignored
    }

    fn handle_drag(&mut self, event: &MouseEvent, pane_tree: &mut PaneTree) -> MouseResult {
        if self.selection.selecting {
            if let Some(pane_id) = pane_tree.focused_pane_id() {
                if let Some(pane) = pane_tree.get_pane(pane_id) {
                    let (row, col) = self.pixel_to_char(event.x, event.y, pane.rect());
                    self.selection.update_selection(row, col);
                    return MouseResult::SelectionUpdated;
                }
            }
        }
        MouseResult::Ignored
    }

    /// 处理滚轮事件
    pub fn handle_scroll_event(
        &mut self,
        event: &ScrollEvent,
        pane_tree: &mut PaneTree,
    ) -> MouseResult {
        // 查找滚轮下的Pane
        if let Some(pane_id) = pane_tree.find_pane_at(event.x, event.y) {
            let _pane = pane_tree.get_pane_mut(pane_id);
            // TODO: 实现滚动
            let _lines = (event.delta_y / self.char_height).round() as i32;

            return MouseResult::NeedsRedraw;
        }

        MouseResult::Ignored
    }

    /// 获取当前选择
    pub fn selection(&self) -> &Selection {
        &self.selection
    }

    /// 清除选择
    pub fn clear_selection(&mut self) {
        self.selection.clear();
    }

    /// 获取选中的文本
    pub fn get_selected_text(&self, pane_tree: &PaneTree) -> Option<String> {
        let (start, end) = self.selection.normalized()?;
        let pane = pane_tree.focused_pane()?;

        let mut text = String::new();

        for row in start.0..=end.0 {
            if let Some(line) = pane.get_render_line(row) {
                let start_col = if row == start.0 { start.1 } else { 0 };
                let end_col = if row == end.0 { end.1 } else { line.len() };

                for cell in line.iter().take(end_col.min(line.len())).skip(start_col) {
                    text.push(cell.ch);
                }

                // 添加换行（除了最后一行）
                if row < end.0 {
                    text.push('\n');
                }
            }
        }

        if text.is_empty() {
            None
        } else {
            Some(text)
        }
    }
}

impl Default for MouseHandler {
    fn default() -> Self {
        Self::new(8.0, 16.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_selection() {
        let mut selection = Selection::new();
        assert!(!selection.is_active());

        selection.start_selection(0, 5);
        assert!(selection.selecting);

        selection.update_selection(2, 10);
        assert_eq!(selection.end, Some((2, 10)));

        selection.end_selection();
        assert!(!selection.selecting);
        assert!(selection.is_active());
    }

    #[test]
    fn test_selection_normalized() {
        let mut selection = Selection::new();
        selection.start = Some((5, 10));
        selection.end = Some((2, 5));

        let normalized = selection.normalized().unwrap();
        assert_eq!(normalized, ((2, 5), (5, 10)));
    }

    #[test]
    fn test_pixel_to_char() {
        let handler = MouseHandler::new(10.0, 20.0);
        let rect = Rect::new(100.0, 50.0, 800.0, 600.0);

        let (row, col) = handler.pixel_to_char(150.0, 90.0, &rect);
        assert_eq!(col, 5);  // (150 - 100) / 10 = 5
        assert_eq!(row, 2);  // (90 - 50) / 20 = 2
    }
}