//! 文本渲染引擎
//! 将终端缓冲区内容转换为渲染数据

use super::theme::{Color, TerminalPalette};
use crate::pane::RenderCell;

/// 文本渲染器
pub struct TextRenderer {
    char_width: f32,
    char_height: f32,
    palette: TerminalPalette,
}

impl TextRenderer {
    pub fn new(char_width: f32, char_height: f32) -> Self {
        Self {
            char_width,
            char_height,
            palette: TerminalPalette::new(),
        }
    }

    pub fn set_char_size(&mut self, width: f32, height: f32) {
        self.char_width = width;
        self.char_height = height;
    }

    pub fn set_palette(&mut self, palette: TerminalPalette) {
        self.palette = palette;
    }

    pub fn render_cell(&self, cell: &RenderCell, row: usize, col: usize) -> CellRenderData {
        CellRenderData {
            ch: cell.ch,
            x: col as f32 * self.char_width,
            y: row as f32 * self.char_height,
            width: self.char_width,
            height: self.char_height,
            fg: self.palette.get(cell.fg),
            bg: self.palette.get(cell.bg),
            bold: cell.bold,
            italic: cell.italic,
            underline: cell.underline,
        }
    }

    pub fn render_line(&self, cells: &[RenderCell], row: usize) -> Vec<CellRenderData> {
        cells.iter().enumerate()
            .map(|(col, cell)| self.render_cell(cell, row, col))
            .collect()
    }

    pub fn render_screen(&self, lines: &[Vec<RenderCell>]) -> ScreenRenderData {
        let rows: Vec<Vec<CellRenderData>> = lines.iter().enumerate()
            .map(|(row, cells)| self.render_line(cells, row))
            .collect();
        ScreenRenderData {
            rows,
            char_width: self.char_width,
            char_height: self.char_height,
        }
    }

    pub fn render_line_optimized(&self, cells: &[RenderCell], row: usize) -> Vec<TextRun> {
        if cells.is_empty() {
            return Vec::new();
        }

        let mut runs = Vec::new();
        let mut current_run = TextRun {
            text: String::new(),
            x: 0.0,
            y: row as f32 * self.char_height,
            fg: self.palette.get(cells[0].fg),
            bg: self.palette.get(cells[0].bg),
            bold: cells[0].bold,
            italic: cells[0].italic,
            underline: cells[0].underline,
        };

        for (col, cell) in cells.iter().enumerate() {
            let fg = self.palette.get(cell.fg);
            let bg = self.palette.get(cell.bg);

            let same_style = fg == current_run.fg
                && bg == current_run.bg
                && cell.bold == current_run.bold
                && cell.italic == current_run.italic
                && cell.underline == current_run.underline;

            if same_style {
                current_run.text.push(cell.ch);
            } else {
                if !current_run.text.is_empty() {
                    runs.push(current_run);
                }
                current_run = TextRun {
                    text: cell.ch.to_string(),
                    x: col as f32 * self.char_width,
                    y: row as f32 * self.char_height,
                    fg,
                    bg,
                    bold: cell.bold,
                    italic: cell.italic,
                    underline: cell.underline,
                };
            }
        }

        if !current_run.text.is_empty() {
            runs.push(current_run);
        }
        runs
    }

    pub fn pixel_to_char(&self, x: f32, y: f32) -> (usize, usize) {
        let col = (x / self.char_width).floor() as usize;
        let row = (y / self.char_height).floor() as usize;
        (row, col)
    }

    pub fn render_selection(&self, start: (usize, usize), end: (usize, usize), cols: usize, color: Color) -> SelectionRenderData {
        let mut regions = Vec::new();
        let (start_row, start_col, end_row, end_col) = if start.0 < end.0 || (start.0 == end.0 && start.1 <= end.1) {
            (start.0, start.1, end.0, end.1)
        } else {
            (end.0, end.1, start.0, start.1)
        };

        for row in start_row..=end_row {
            let col_start = if row == start_row { start_col } else { 0 };
            let col_end = if row == end_row { end_col } else { cols };
            if col_start < col_end {
                regions.push(SelectionRegion {
                    x: col_start as f32 * self.char_width,
                    y: row as f32 * self.char_height,
                    width: (col_end - col_start) as f32 * self.char_width,
                    height: self.char_height,
                });
            }
        }
        SelectionRenderData { regions, color }
    }
}

impl Default for TextRenderer {
    fn default() -> Self {
        Self::new(8.0, 16.0)
    }
}

#[derive(Clone, Debug)]
pub struct CellRenderData {
    pub ch: char,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub fg: Color,
    pub bg: Color,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
}

#[derive(Clone, Debug)]
pub struct ScreenRenderData {
    pub rows: Vec<Vec<CellRenderData>>,
    pub char_width: f32,
    pub char_height: f32,
}

#[derive(Clone, Debug)]
pub struct TextRun {
    pub text: String,
    pub x: f32,
    pub y: f32,
    pub fg: Color,
    pub bg: Color,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
}

#[derive(Clone, Debug)]
pub struct SelectionRenderData {
    pub regions: Vec<SelectionRegion>,
    pub color: Color,
}

#[derive(Clone, Debug)]
pub struct SelectionRegion {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_cell(ch: char, fg: u8, bg: u8) -> RenderCell {
        RenderCell { ch, fg, bg, bold: false, italic: false, underline: false }
    }

    #[test]
    fn test_render_cell() {
        let renderer = TextRenderer::new(10.0, 20.0);
        let cell = make_cell('A', 7, 0);
        let data = renderer.render_cell(&cell, 2, 5);
        assert_eq!(data.ch, 'A');
        assert_eq!(data.x, 50.0);
        assert_eq!(data.y, 40.0);
    }

    #[test]
    fn test_pixel_to_char() {
        let renderer = TextRenderer::new(10.0, 20.0);
        let (row, col) = renderer.pixel_to_char(55.0, 45.0);
        assert_eq!(col, 5);
        assert_eq!(row, 2);
    }
}