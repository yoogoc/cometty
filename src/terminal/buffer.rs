//! 终端缓冲区（屏幕数据）
//! 管理终端屏幕内容、滚动历史和光标位置

use crate::terminal::cell::TerminalCell;
use crate::terminal::color::Color;
use crate::terminal::parser::{
    AnsiParser, CsiCommand, ControlChar, EraseMode, ParseResult, SgrParam,
};

/// 终端行
#[derive(Clone, Debug)]
pub struct TerminalLine {
    /// 行中的单元格
    cells: Vec<TerminalCell>,
    /// 是否是换行结束（用于复制时判断）
    pub wrapped: bool,
}

impl TerminalLine {
    pub fn new(cols: usize) -> Self {
        Self {
            cells: vec![TerminalCell::default(); cols],
            wrapped: false,
        }
    }

    pub fn cells(&self) -> &[TerminalCell] {
        &self.cells
    }

    pub fn cells_mut(&mut self) -> &mut [TerminalCell] {
        &mut self.cells
    }

    pub fn get(&self, col: usize) -> Option<&TerminalCell> {
        self.cells.get(col)
    }

    pub fn get_mut(&mut self, col: usize) -> Option<&mut TerminalCell> {
        self.cells.get_mut(col)
    }

    pub fn len(&self) -> usize {
        self.cells.len()
    }

    pub fn is_empty(&self) -> bool {
        self.cells.is_empty()
    }

    /// 清除行内容
    pub fn clear(&mut self) {
        for cell in &mut self.cells {
            *cell = TerminalCell::default();
        }
        self.wrapped = false;
    }

    /// 清除从指定列到末尾
    pub fn clear_from(&mut self, col: usize) {
        for cell in self.cells.iter_mut().skip(col) {
            *cell = TerminalCell::default();
        }
    }

    /// 清除从开始到指定列
    pub fn clear_to(&mut self, col: usize) {
        for cell in self.cells.iter_mut().take(col + 1) {
            *cell = TerminalCell::default();
        }
    }

    /// 调整行宽度
    pub fn resize(&mut self, new_cols: usize) {
        self.cells.resize(new_cols, TerminalCell::default());
    }

    /// 在指定位置插入单元格
    pub fn insert_cell(&mut self, col: usize, cell: TerminalCell) {
        if col <= self.cells.len() {
            self.cells.insert(col, cell);
        }
    }

    /// 移除指定位置的单元格
    pub fn remove_cell(&mut self, col: usize) -> Option<TerminalCell> {
        if col < self.cells.len() {
            Some(self.cells.remove(col))
        } else {
            None
        }
    }

    /// 移除最后一个单元格
    pub fn pop_cell(&mut self) -> Option<TerminalCell> {
        self.cells.pop()
    }

    /// 追加单元格
    pub fn push_cell(&mut self, cell: TerminalCell) {
        self.cells.push(cell);
    }
}

/// 光标状态
#[derive(Clone, Debug)]
pub struct Cursor {
    pub row: u16,
    pub col: u16,
    pub visible: bool,
}

impl Default for Cursor {
    fn default() -> Self {
        Self {
            row: 0,
            col: 0,
            visible: true,
        }
    }
}

/// 字符属性（当前绘制状态）
#[derive(Clone, Debug)]
pub struct CharAttributes {
    pub fg: Color,
    pub bg: Color,
    pub bold: bool,
    pub dim: bool,
    pub italic: bool,
    pub underline: bool,
    pub blink: bool,
    pub reverse: bool,
    pub hidden: bool,
    pub strikethrough: bool,
}

impl Default for CharAttributes {
    fn default() -> Self {
        Self {
            fg: Color::Ansi(7),  // 默认白色前景
            bg: Color::Ansi(0),  // 默认黑色背景
            bold: false,
            dim: false,
            italic: false,
            underline: false,
            blink: false,
            reverse: false,
            hidden: false,
            strikethrough: false,
        }
    }
}

/// 终端缓冲区
pub struct TerminalBuffer {
    /// 可见屏幕行
    lines: Vec<TerminalLine>,
    /// 滚动历史（上方已滚出的行）
    scrollback: Vec<TerminalLine>,
    /// 屏幕行数
    rows: u16,
    /// 屏幕列数
    cols: u16,
    /// 最大滚动历史行数
    max_scrollback: usize,
    /// 光标位置
    cursor: Cursor,
    /// 保存的光标位置
    saved_cursor: Option<Cursor>,
    /// 当前字符属性
    attrs: CharAttributes,
    /// 滚动区域（顶部行，底部行）
    scroll_region: (u16, u16),
    /// ANSI解析器
    parser: AnsiParser,
    /// 滚动偏移（用于查看历史）
    scroll_offset: usize,
}

impl TerminalBuffer {
    pub fn new(rows: usize, cols: u16) -> Self {
        let rows = rows as u16;
        let lines = (0..rows)
            .map(|_| TerminalLine::new(cols as usize))
            .collect();

        Self {
            lines,
            scrollback: Vec::new(),
            rows,
            cols,
            max_scrollback: 10000,
            cursor: Cursor::default(),
            saved_cursor: None,
            attrs: CharAttributes::default(),
            scroll_region: (0, rows.saturating_sub(1)),
            parser: AnsiParser::new(),
            scroll_offset: 0,
        }
    }

    /// 获取屏幕行数
    pub fn rows(&self) -> u16 {
        self.rows
    }

    /// 获取屏幕列数
    pub fn cols(&self) -> u16 {
        self.cols
    }

    /// 获取光标
    pub fn cursor(&self) -> &Cursor {
        &self.cursor
    }

    /// 获取指定行
    pub fn get_line(&self, row: u16) -> Option<&TerminalLine> {
        self.lines.get(row as usize)
    }

    /// 获取可见区域的所有行
    pub fn visible_lines(&self) -> &[TerminalLine] {
        &self.lines
    }

    /// 获取滚动历史行数
    pub fn scrollback_len(&self) -> usize {
        self.scrollback.len()
    }

    /// 获取当前滚动偏移
    pub fn scroll_offset(&self) -> usize {
        self.scroll_offset
    }

    /// 向上滚动查看历史
    pub fn scroll_up(&mut self, amount: usize) {
        self.scroll_offset = (self.scroll_offset + amount).min(self.scrollback.len());
    }

    /// 向下滚动
    pub fn scroll_down(&mut self, amount: usize) {
        self.scroll_offset = self.scroll_offset.saturating_sub(amount);
    }

    /// 重置滚动到底部
    pub fn scroll_to_bottom(&mut self) {
        self.scroll_offset = 0;
    }

    /// 处理输入数据
    pub fn process_input(&mut self, data: &[u8]) {
        let results = self.parser.parse(data);
        for result in results {
            self.handle_parse_result(result);
        }
    }

    fn handle_parse_result(&mut self, result: ParseResult) {
        match result {
            ParseResult::Print(ch) => self.print_char(ch),
            ParseResult::Control(ctrl) => self.handle_control(ctrl),
            ParseResult::Csi(cmd) => self.handle_csi(cmd),
            ParseResult::Osc(_osc) => {
                // OSC命令暂时忽略（如设置窗口标题）
            }
            ParseResult::NeedMore | ParseResult::Invalid => {}
        }
    }

    fn print_char(&mut self, ch: char) {
        // 检查是否需要换行
        if self.cursor.col >= self.cols {
            self.wrap_line();
        }

        // 预先计算颜色值，避免借用冲突
        let fg = self.get_effective_fg();
        let bg = self.get_effective_bg();
        let bold = self.attrs.bold;
        let italic = self.attrs.italic;
        let underline = self.attrs.underline;

        // 写入字符
        if let Some(line) = self.lines.get_mut(self.cursor.row as usize) {
            if let Some(cell) = line.get_mut(self.cursor.col as usize) {
                cell.ch = ch;
                cell.fg = fg;
                cell.bg = bg;
                cell.bold = bold;
                cell.italic = italic;
                cell.underline = underline;
            }
        }

        // 移动光标
        self.cursor.col += 1;
    }

    fn get_effective_fg(&self) -> u8 {
        if self.attrs.reverse {
            self.color_to_index(&self.attrs.bg)
        } else {
            self.color_to_index(&self.attrs.fg)
        }
    }

    fn get_effective_bg(&self) -> u8 {
        if self.attrs.reverse {
            self.color_to_index(&self.attrs.fg)
        } else {
            self.color_to_index(&self.attrs.bg)
        }
    }

    fn color_to_index(&self, color: &Color) -> u8 {
        match color {
            Color::Ansi(idx) => *idx,
            Color::Indexed(idx) => *idx,
            Color::Rgb(_, _, _) => 7, // 简化处理，RGB映射到白色
        }
    }

    fn wrap_line(&mut self) {
        if let Some(line) = self.lines.get_mut(self.cursor.row as usize) {
            line.wrapped = true;
        }
        self.cursor.col = 0;
        self.move_cursor_down(1);
    }

    fn handle_control(&mut self, ctrl: ControlChar) {
        match ctrl {
            ControlChar::Bell => {
                // 响铃 - 可以触发系统通知
                tracing::debug!("Bell");
            }
            ControlChar::Backspace => {
                if self.cursor.col > 0 {
                    self.cursor.col -= 1;
                }
            }
            ControlChar::Tab => {
                // 移动到下一个制表位（每8列）
                let next_tab = ((self.cursor.col / 8) + 1) * 8;
                self.cursor.col = next_tab.min(self.cols - 1);
            }
            ControlChar::LineFeed | ControlChar::VerticalTab | ControlChar::FormFeed => {
                // Unix风格：LF同时执行换行和回车
                self.cursor.col = 0;
                self.move_cursor_down(1);
            }
            ControlChar::CarriageReturn => {
                self.cursor.col = 0;
            }
        }
    }

    fn handle_csi(&mut self, cmd: CsiCommand) {
        match cmd {
            CsiCommand::CursorUp(n) => {
                self.cursor.row = self.cursor.row.saturating_sub(n);
            }
            CsiCommand::CursorDown(n) => {
                self.cursor.row = (self.cursor.row + n).min(self.rows - 1);
            }
            CsiCommand::CursorForward(n) => {
                self.cursor.col = (self.cursor.col + n).min(self.cols - 1);
            }
            CsiCommand::CursorBack(n) => {
                self.cursor.col = self.cursor.col.saturating_sub(n);
            }
            CsiCommand::CursorPosition { row, col } => {
                self.cursor.row = (row.saturating_sub(1)).min(self.rows - 1);
                self.cursor.col = (col.saturating_sub(1)).min(self.cols - 1);
            }
            CsiCommand::EraseDisplay(mode) => {
                self.erase_display(mode);
            }
            CsiCommand::EraseLine(mode) => {
                self.erase_line(mode);
            }
            CsiCommand::SetGraphicRendition(params) => {
                self.apply_sgr(params);
            }
            CsiCommand::SetScrollRegion { top, bottom } => {
                let top = top.saturating_sub(1);
                let bottom = if bottom == 0 {
                    self.rows - 1
                } else {
                    (bottom - 1).min(self.rows - 1)
                };
                self.scroll_region = (top, bottom);
                self.cursor.row = 0;
                self.cursor.col = 0;
            }
            CsiCommand::SaveCursor => {
                self.saved_cursor = Some(self.cursor.clone());
            }
            CsiCommand::RestoreCursor => {
                if let Some(saved) = self.saved_cursor.take() {
                    self.cursor = saved;
                }
            }
            CsiCommand::SetCursorVisible(visible) => {
                self.cursor.visible = visible;
            }
            CsiCommand::InsertLines(n) => {
                self.insert_lines(n);
            }
            CsiCommand::DeleteLines(n) => {
                self.delete_lines(n);
            }
            CsiCommand::InsertChars(n) => {
                self.insert_chars(n);
            }
            CsiCommand::DeleteChars(n) => {
                self.delete_chars(n);
            }
            CsiCommand::DeviceStatusReport => {
                // 需要响应，但这里无法直接写回PTY
            }
            CsiCommand::Unknown(_, _) => {}
        }
    }

    fn move_cursor_down(&mut self, n: u16) {
        let new_row = self.cursor.row + n;

        if new_row > self.scroll_region.1 {
            // 需要滚动
            let scroll_amount = new_row - self.scroll_region.1;
            self.scroll_up_region(scroll_amount);
            self.cursor.row = self.scroll_region.1;
        } else {
            self.cursor.row = new_row;
        }
    }

    fn scroll_up_region(&mut self, amount: u16) {
        let top = self.scroll_region.0 as usize;
        let bottom = self.scroll_region.1 as usize;

        for _ in 0..amount {
            // 保存顶行到滚动历史
            if top == 0 {
                let line = self.lines[top].clone();
                self.scrollback.push(line);
                if self.scrollback.len() > self.max_scrollback {
                    self.scrollback.remove(0);
                }
            }

            // 移动行
            for row in top..bottom {
                self.lines.swap(row, row + 1);
            }

            // 清除底行
            self.lines[bottom].clear();
        }
    }

    fn erase_display(&mut self, mode: EraseMode) {
        match mode {
            EraseMode::ToEnd => {
                // 清除从光标到屏幕末尾
                if let Some(line) = self.lines.get_mut(self.cursor.row as usize) {
                    line.clear_from(self.cursor.col as usize);
                }
                for row in (self.cursor.row + 1) as usize..self.rows as usize {
                    if let Some(line) = self.lines.get_mut(row) {
                        line.clear();
                    }
                }
            }
            EraseMode::ToBeginning => {
                // 清除从屏幕开始到光标
                for row in 0..self.cursor.row as usize {
                    if let Some(line) = self.lines.get_mut(row) {
                        line.clear();
                    }
                }
                if let Some(line) = self.lines.get_mut(self.cursor.row as usize) {
                    line.clear_to(self.cursor.col as usize);
                }
            }
            EraseMode::All => {
                // 清除整个屏幕
                for line in &mut self.lines {
                    line.clear();
                }
            }
        }
    }

    fn erase_line(&mut self, mode: EraseMode) {
        if let Some(line) = self.lines.get_mut(self.cursor.row as usize) {
            match mode {
                EraseMode::ToEnd => line.clear_from(self.cursor.col as usize),
                EraseMode::ToBeginning => line.clear_to(self.cursor.col as usize),
                EraseMode::All => line.clear(),
            }
        }
    }

    fn apply_sgr(&mut self, params: Vec<SgrParam>) {
        for param in params {
            match param {
                SgrParam::Reset => self.attrs = CharAttributes::default(),
                SgrParam::Bold => self.attrs.bold = true,
                SgrParam::Dim => self.attrs.dim = true,
                SgrParam::Italic => self.attrs.italic = true,
                SgrParam::Underline => self.attrs.underline = true,
                SgrParam::Blink => self.attrs.blink = true,
                SgrParam::Reverse => self.attrs.reverse = true,
                SgrParam::Hidden => self.attrs.hidden = true,
                SgrParam::Strikethrough => self.attrs.strikethrough = true,
                SgrParam::NoBold => self.attrs.bold = false,
                SgrParam::NoItalic => self.attrs.italic = false,
                SgrParam::NoUnderline => self.attrs.underline = false,
                SgrParam::NoBlink => self.attrs.blink = false,
                SgrParam::NoReverse => self.attrs.reverse = false,
                SgrParam::NoHidden => self.attrs.hidden = false,
                SgrParam::NoStrikethrough => self.attrs.strikethrough = false,
                SgrParam::ForegroundColor(color) => self.attrs.fg = color,
                SgrParam::BackgroundColor(color) => self.attrs.bg = color,
                SgrParam::DefaultForeground => self.attrs.fg = Color::Ansi(7),
                SgrParam::DefaultBackground => self.attrs.bg = Color::Ansi(0),
            }
        }
    }

    fn insert_lines(&mut self, n: u16) {
        let row = self.cursor.row as usize;
        let bottom = self.scroll_region.1 as usize;

        for _ in 0..n {
            if row <= bottom {
                // 移除底行
                if bottom < self.lines.len() {
                    self.lines.remove(bottom);
                }
                // 在当前行插入新行
                self.lines.insert(row, TerminalLine::new(self.cols as usize));
            }
        }
    }

    fn delete_lines(&mut self, n: u16) {
        let row = self.cursor.row as usize;
        let bottom = self.scroll_region.1 as usize;

        for _ in 0..n {
            if row <= bottom && row < self.lines.len() {
                self.lines.remove(row);
                // 在底部添加新行
                if bottom < self.lines.len() {
                    self.lines.insert(bottom, TerminalLine::new(self.cols as usize));
                } else {
                    self.lines.push(TerminalLine::new(self.cols as usize));
                }
            }
        }
    }

    fn insert_chars(&mut self, n: u16) {
        if let Some(line) = self.lines.get_mut(self.cursor.row as usize) {
            let col = self.cursor.col as usize;
            let cols = self.cols as usize;

            for _ in 0..n {
                if col < cols {
                    // 移除最后一个字符
                    if !line.is_empty() {
                        line.pop_cell();
                    }
                    // 在当前位置插入空格
                    line.insert_cell(col, TerminalCell::default());
                }
            }

            // 确保行长度正确
            line.resize(cols);
        }
    }

    fn delete_chars(&mut self, n: u16) {
        if let Some(line) = self.lines.get_mut(self.cursor.row as usize) {
            let col = self.cursor.col as usize;
            let cols = self.cols as usize;

            for _ in 0..n {
                if col < line.len() {
                    line.remove_cell(col);
                    line.push_cell(TerminalCell::default());
                }
            }

            // 确保行长度正确
            line.resize(cols);
        }
    }

    /// 调整缓冲区大小
    pub fn resize(&mut self, new_rows: u16, new_cols: u16) {
        // 调整现有行的宽度
        for line in &mut self.lines {
            line.resize(new_cols as usize);
        }

        // 调整行数
        if new_rows > self.rows {
            // 添加新行
            for _ in self.rows..new_rows {
                self.lines.push(TerminalLine::new(new_cols as usize));
            }
        } else if new_rows < self.rows {
            // 移除多余的行（保存到滚动历史）
            while self.lines.len() > new_rows as usize {
                let line = self.lines.remove(0);
                self.scrollback.push(line);
                if self.scrollback.len() > self.max_scrollback {
                    self.scrollback.remove(0);
                }
            }
        }

        self.rows = new_rows;
        self.cols = new_cols;
        self.scroll_region = (0, new_rows.saturating_sub(1));

        // 确保光标在有效范围内
        self.cursor.row = self.cursor.row.min(new_rows.saturating_sub(1));
        self.cursor.col = self.cursor.col.min(new_cols.saturating_sub(1));
    }

    /// 获取屏幕内容为字符串（用于调试）
    pub fn content_as_string(&self) -> String {
        let mut result = String::new();
        for line in &self.lines {
            for cell in line.cells() {
                result.push(cell.ch);
            }
            result.push('\n');
        }
        result
    }
}

impl Default for TerminalBuffer {
    fn default() -> Self {
        Self::new(24, 80)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_buffer() {
        let buffer = TerminalBuffer::new(24, 80);
        assert_eq!(buffer.rows(), 24);
        assert_eq!(buffer.cols(), 80);
        assert_eq!(buffer.cursor().row, 0);
        assert_eq!(buffer.cursor().col, 0);
    }

    #[test]
    fn test_print_char() {
        let mut buffer = TerminalBuffer::new(24, 80);
        buffer.process_input(b"Hello");

        let line = buffer.get_line(0).unwrap();
        assert_eq!(line.get(0).unwrap().ch, 'H');
        assert_eq!(line.get(1).unwrap().ch, 'e');
        assert_eq!(line.get(4).unwrap().ch, 'o');
        assert_eq!(buffer.cursor().col, 5);
    }

    #[test]
    fn test_newline() {
        let mut buffer = TerminalBuffer::new(24, 80);
        buffer.process_input(b"Line1\nLine2");

        let line0 = buffer.get_line(0).unwrap();
        let line1 = buffer.get_line(1).unwrap();
        assert_eq!(line0.get(0).unwrap().ch, 'L');
        assert_eq!(line1.get(0).unwrap().ch, 'L');
        assert_eq!(buffer.cursor().row, 1);
    }

    #[test]
    fn test_cursor_movement() {
        let mut buffer = TerminalBuffer::new(24, 80);
        // ESC[5;10H - 移动到第5行第10列
        buffer.process_input(b"\x1b[5;10H");
        assert_eq!(buffer.cursor().row, 4); // 0-indexed
        assert_eq!(buffer.cursor().col, 9);
    }

    #[test]
    fn test_erase_display() {
        let mut buffer = TerminalBuffer::new(24, 80);
        buffer.process_input(b"Hello World");
        buffer.process_input(b"\x1b[2J"); // Clear entire screen

        let line = buffer.get_line(0).unwrap();
        assert_eq!(line.get(0).unwrap().ch, ' ');
    }

    #[test]
    fn test_sgr_colors() {
        let mut buffer = TerminalBuffer::new(24, 80);
        // ESC[1;31m - Bold red
        buffer.process_input(b"\x1b[1;31mRed");

        let line = buffer.get_line(0).unwrap();
        let cell = line.get(0).unwrap();
        assert_eq!(cell.ch, 'R');
        assert!(cell.bold);
        assert_eq!(cell.fg, 1); // Red
    }

    #[test]
    fn test_resize() {
        let mut buffer = TerminalBuffer::new(24, 80);
        buffer.process_input(b"Test");
        buffer.resize(10, 40);

        assert_eq!(buffer.rows(), 10);
        assert_eq!(buffer.cols(), 40);
    }
}