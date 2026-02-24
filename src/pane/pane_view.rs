//! 单个Pane视图
//! 包含终端缓冲区、PTY处理器和渲染状态

use std::sync::Arc;
use parking_lot::Mutex;

use crate::error::{AppError, AppResult};
use crate::terminal::buffer::TerminalBuffer;
use crate::terminal::pty::PtyHandler;
use super::layout::Rect;

/// Pane唯一标识符
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PaneId(pub u64);

impl PaneId {
    pub fn new(id: u64) -> Self {
        Self(id)
    }
}

/// Pane状态
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaneState {
    /// 正常运行
    Running,
    /// 已退出（Shell进程结束）
    Exited,
    /// 暂停
    Paused,
}

/// 单个Pane视图
pub struct PaneView {
    /// Pane唯一标识
    pub id: PaneId,
    /// 终端缓冲区
    buffer: TerminalBuffer,
    /// PTY处理器（可选，共享所有权）
    pty: Option<Arc<Mutex<PtyHandler>>>,
    /// 当前布局区域
    rect: Rect,
    /// Pane状态
    state: PaneState,
    /// 是否获得焦点
    focused: bool,
    /// 标题（通常是Shell或运行的命令）
    title: String,
}

impl PaneView {
    /// 创建新的Pane（不带PTY）
    pub fn new(id: PaneId, rows: u16, cols: u16) -> Self {
        Self {
            id,
            buffer: TerminalBuffer::new(rows as usize, cols),
            pty: None,
            rect: Rect::default(),
            state: PaneState::Running,
            focused: false,
            title: String::from("Shell"),
        }
    }

    /// 创建带PTY的Pane
    pub fn with_pty(id: PaneId, rows: u16, cols: u16) -> AppResult<Self> {
        let pty_handler = PtyHandler::new(rows, cols)?;
        let mut pane = Self::new(id, rows, cols);
        pane.pty = Some(Arc::new(Mutex::new(pty_handler)));
        Ok(pane)
    }

    /// 附加现有的PTY处理器
    pub fn attach_pty(&mut self, pty: Arc<Mutex<PtyHandler>>) {
        self.pty = Some(pty);
    }

    /// 获取Pane ID
    pub fn id(&self) -> PaneId {
        self.id
    }

    /// 获取终端缓冲区引用
    pub fn buffer(&self) -> &TerminalBuffer {
        &self.buffer
    }

    /// 获取终端缓冲区可变引用
    pub fn buffer_mut(&mut self) -> &mut TerminalBuffer {
        &mut self.buffer
    }

    /// 获取PTY处理器
    pub fn pty(&self) -> Option<&Arc<Mutex<PtyHandler>>> {
        self.pty.as_ref()
    }

    /// 获取当前布局区域
    pub fn rect(&self) -> &Rect {
        &self.rect
    }

    /// 设置布局区域
    pub fn set_rect(&mut self, rect: Rect) {
        self.rect = rect;
    }

    /// 获取Pane状态
    pub fn state(&self) -> PaneState {
        self.state
    }

    /// 设置Pane状态
    pub fn set_state(&mut self, state: PaneState) {
        self.state = state;
    }

    /// 是否获得焦点
    pub fn is_focused(&self) -> bool {
        self.focused
    }

    /// 设置焦点状态
    pub fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
    }

    /// 获取标题
    pub fn title(&self) -> &str {
        &self.title
    }

    /// 设置标题
    pub fn set_title(&mut self, title: String) {
        self.title = title;
    }

    /// 写入数据到PTY
    pub fn write_input(&self, data: &[u8]) -> AppResult<usize> {
        if let Some(pty) = &self.pty {
            let handler = pty.lock();
            handler.write_input(data)
        } else {
            Err(AppError::pty("No PTY attached to this pane".to_string()))
        }
    }

    /// 处理PTY输出（将数据写入缓冲区）
    pub fn process_output(&mut self, data: &[u8]) {
        self.buffer.process_input(data);
    }

    /// 调整Pane大小
    pub fn resize(&mut self, rows: u16, cols: u16) -> AppResult<()> {
        // 调整缓冲区大小
        self.buffer.resize(rows, cols);

        // 调整PTY大小
        if let Some(pty) = &self.pty {
            let handler = pty.lock();
            handler.resize(rows, cols)?;
        }

        Ok(())
    }

    /// 获取光标位置
    pub fn cursor_position(&self) -> (u16, u16) {
        let cursor = self.buffer.cursor();
        (cursor.row, cursor.col)
    }

    /// 光标是否可见
    pub fn cursor_visible(&self) -> bool {
        self.buffer.cursor().visible
    }

    /// 获取指定行的内容用于渲染
    pub fn get_render_line(&self, row: usize) -> Option<Vec<RenderCell>> {
        self.buffer.get_line(row as u16).map(|line| {
            line.cells()
                .iter()
                .map(|cell| RenderCell {
                    ch: cell.ch,
                    fg: cell.fg,
                    bg: cell.bg,
                    bold: cell.bold,
                    italic: cell.italic,
                    underline: cell.underline,
                })
                .collect()
        })
    }

    /// 获取所有可见行用于渲染
    pub fn get_visible_content(&self) -> Vec<Vec<RenderCell>> {
        let rows = self.buffer.rows() as usize;
        (0..rows)
            .filter_map(|row| self.get_render_line(row))
            .collect()
    }
}

/// 用于渲染的单元格数据
#[derive(Clone, Debug)]
pub struct RenderCell {
    pub ch: char,
    pub fg: u8,
    pub bg: u8,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
}

impl Default for RenderCell {
    fn default() -> Self {
        Self {
            ch: ' ',
            fg: 7,  // 默认前景色（白色）
            bg: 0,  // 默认背景色（黑色）
            bold: false,
            italic: false,
            underline: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pane_creation() {
        let pane = PaneView::new(PaneId::new(1), 24, 80);
        assert_eq!(pane.id(), PaneId::new(1));
        assert_eq!(pane.state(), PaneState::Running);
        assert!(!pane.is_focused());
    }

    #[test]
    fn test_pane_process_output() {
        let mut pane = PaneView::new(PaneId::new(1), 24, 80);
        pane.process_output(b"Hello");

        let line = pane.get_render_line(0).unwrap();
        assert_eq!(line[0].ch, 'H');
        assert_eq!(line[1].ch, 'e');
    }

    #[test]
    fn test_pane_focus() {
        let mut pane = PaneView::new(PaneId::new(1), 24, 80);
        assert!(!pane.is_focused());

        pane.set_focused(true);
        assert!(pane.is_focused());
    }
}