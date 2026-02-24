//! 光标渲染
//! 管理终端光标的样式和闪烁

use std::time::{Duration, Instant};

/// 光标样式
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum CursorStyle {
    #[default]
    Block,
    Underline,
    Bar,
}

/// 光标状态
#[derive(Clone, Debug)]
pub struct CursorState {
    pub style: CursorStyle,
    pub visible: bool,
    pub blink_enabled: bool,
    pub blink_period: Duration,
    last_blink: Instant,
    blink_visible: bool,
    pub row: u16,
    pub col: u16,
}

impl CursorState {
    pub fn new() -> Self {
        Self {
            style: CursorStyle::Block,
            visible: true,
            blink_enabled: true,
            blink_period: Duration::from_millis(530),
            last_blink: Instant::now(),
            blink_visible: true,
            row: 0,
            col: 0,
        }
    }

    pub fn update(&mut self) {
        if !self.blink_enabled {
            self.blink_visible = true;
            return;
        }
        let now = Instant::now();
        if now.duration_since(self.last_blink) >= self.blink_period {
            self.blink_visible = !self.blink_visible;
            self.last_blink = now;
        }
    }

    pub fn reset_blink(&mut self) {
        self.blink_visible = true;
        self.last_blink = Instant::now();
    }

    pub fn set_position(&mut self, row: u16, col: u16) {
        self.row = row;
        self.col = col;
        self.reset_blink();
    }

    pub fn should_render(&self) -> bool {
        self.visible && self.blink_visible
    }
}

impl Default for CursorState {
    fn default() -> Self {
        Self::new()
    }
}

/// 光标渲染器
pub struct CursorRenderer {
    char_width: f32,
    char_height: f32,
}

impl CursorRenderer {
    pub fn new(char_width: f32, char_height: f32) -> Self {
        Self { char_width, char_height }
    }

    pub fn render_data(&self, cursor: &CursorState, base_x: f32, base_y: f32) -> CursorRenderData {
        let x = base_x + cursor.col as f32 * self.char_width;
        let y = base_y + cursor.row as f32 * self.char_height;

        let (width, height) = match cursor.style {
            CursorStyle::Block => (self.char_width, self.char_height),
            CursorStyle::Underline => (self.char_width, 2.0),
            CursorStyle::Bar => (2.0, self.char_height),
        };

        let y_offset = match cursor.style {
            CursorStyle::Underline => self.char_height - 2.0,
            _ => 0.0,
        };

        CursorRenderData {
            x,
            y: y + y_offset,
            width,
            height,
            style: cursor.style,
            visible: cursor.should_render(),
        }
    }
}

impl Default for CursorRenderer {
    fn default() -> Self {
        Self::new(8.0, 16.0)
    }
}

/// 光标渲染数据
#[derive(Clone, Debug)]
pub struct CursorRenderData {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub style: CursorStyle,
    pub visible: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cursor_state() {
        let mut cursor = CursorState::new();
        assert!(cursor.should_render());
        cursor.set_position(5, 10);
        assert_eq!(cursor.row, 5);
        assert_eq!(cursor.col, 10);
    }

    #[test]
    fn test_cursor_renderer() {
        let renderer = CursorRenderer::new(10.0, 20.0);
        let cursor = CursorState { row: 2, col: 5, ..Default::default() };
        let data = renderer.render_data(&cursor, 0.0, 0.0);
        assert_eq!(data.x, 50.0);
        assert_eq!(data.y, 40.0);
    }
}