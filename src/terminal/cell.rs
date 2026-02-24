/// 终端单元格（字符+属性）
#[derive(Clone, Debug)]
pub struct TerminalCell {
    pub ch: char,
    pub fg: u8,
    pub bg: u8,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
}

impl Default for TerminalCell {
    fn default() -> Self {
        Self {
            ch: ' ',
            fg: 7,
            bg: 0,
            bold: false,
            italic: false,
            underline: false,
        }
    }
}
