//! ANSI/VT100转义序列解析器
//! 处理终端控制序列，包括颜色、光标移动、屏幕控制等

use crate::terminal::color::Color;

/// 解析器状态
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParserState {
    /// 正常文本状态
    Ground,
    /// 收到ESC字符，等待下一个字符
    Escape,
    /// CSI序列 (ESC [)
    CsiEntry,
    /// CSI参数收集
    CsiParam,
    /// CSI中间字节
    CsiIntermediate,
    /// OSC序列 (ESC ])
    OscString,
    /// DCS序列 (ESC P)
    DcsEntry,
}

/// CSI命令类型
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CsiCommand {
    /// 光标上移 (CUU)
    CursorUp(u16),
    /// 光标下移 (CUD)
    CursorDown(u16),
    /// 光标右移 (CUF)
    CursorForward(u16),
    /// 光标左移 (CUB)
    CursorBack(u16),
    /// 光标移动到指定位置 (CUP)
    CursorPosition { row: u16, col: u16 },
    /// 清除屏幕 (ED)
    EraseDisplay(EraseMode),
    /// 清除行 (EL)
    EraseLine(EraseMode),
    /// 设置图形属性 (SGR)
    SetGraphicRendition(Vec<SgrParam>),
    /// 设置滚动区域 (DECSTBM)
    SetScrollRegion { top: u16, bottom: u16 },
    /// 保存光标位置 (DECSC)
    SaveCursor,
    /// 恢复光标位置 (DECRC)
    RestoreCursor,
    /// 显示/隐藏光标 (DECTCEM)
    SetCursorVisible(bool),
    /// 设备状态报告请求 (DSR)
    DeviceStatusReport,
    /// 插入行 (IL)
    InsertLines(u16),
    /// 删除行 (DL)
    DeleteLines(u16),
    /// 插入字符 (ICH)
    InsertChars(u16),
    /// 删除字符 (DCH)
    DeleteChars(u16),
    /// 未知命令
    Unknown(char, Vec<u16>),
}

/// 擦除模式
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EraseMode {
    /// 从光标到末尾
    ToEnd,
    /// 从开始到光标
    ToBeginning,
    /// 整个区域
    All,
}

/// SGR参数（图形属性）
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SgrParam {
    /// 重置所有属性
    Reset,
    /// 粗体
    Bold,
    /// 暗淡
    Dim,
    /// 斜体
    Italic,
    /// 下划线
    Underline,
    /// 闪烁
    Blink,
    /// 反色
    Reverse,
    /// 隐藏
    Hidden,
    /// 删除线
    Strikethrough,
    /// 取消粗体
    NoBold,
    /// 取消斜体
    NoItalic,
    /// 取消下划线
    NoUnderline,
    /// 取消闪烁
    NoBlink,
    /// 取消反色
    NoReverse,
    /// 取消隐藏
    NoHidden,
    /// 取消删除线
    NoStrikethrough,
    /// 设置前景色
    ForegroundColor(Color),
    /// 设置背景色
    BackgroundColor(Color),
    /// 默认前景色
    DefaultForeground,
    /// 默认背景色
    DefaultBackground,
}

/// 解析结果
#[derive(Debug, Clone)]
pub enum ParseResult {
    /// 普通字符
    Print(char),
    /// 执行CSI命令
    Csi(CsiCommand),
    /// 执行C0控制字符
    Control(ControlChar),
    /// OSC字符串
    Osc(String),
    /// 需要更多数据
    NeedMore,
    /// 无效序列
    Invalid,
}

/// C0控制字符
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControlChar {
    /// 响铃 (BEL)
    Bell,
    /// 退格 (BS)
    Backspace,
    /// 水平制表符 (HT)
    Tab,
    /// 换行 (LF)
    LineFeed,
    /// 垂直制表符 (VT)
    VerticalTab,
    /// 换页 (FF)
    FormFeed,
    /// 回车 (CR)
    CarriageReturn,
}

/// ANSI解析器
pub struct AnsiParser {
    state: ParserState,
    /// CSI参数缓冲区
    params: Vec<u16>,
    /// 当前参数值
    current_param: u16,
    /// 中间字节
    intermediates: Vec<u8>,
    /// OSC字符串缓冲区
    osc_string: String,
}

impl AnsiParser {
    pub fn new() -> Self {
        Self {
            state: ParserState::Ground,
            params: Vec::with_capacity(16),
            current_param: 0,
            intermediates: Vec::with_capacity(4),
            osc_string: String::new(),
        }
    }

    /// 重置解析器状态
    pub fn reset(&mut self) {
        self.state = ParserState::Ground;
        self.params.clear();
        self.current_param = 0;
        self.intermediates.clear();
        self.osc_string.clear();
    }

    /// 解析单个字节
    pub fn parse_byte(&mut self, byte: u8) -> ParseResult {
        match self.state {
            ParserState::Ground => self.parse_ground(byte),
            ParserState::Escape => self.parse_escape(byte),
            ParserState::CsiEntry => self.parse_csi_entry(byte),
            ParserState::CsiParam => self.parse_csi_param(byte),
            ParserState::CsiIntermediate => self.parse_csi_intermediate(byte),
            ParserState::OscString => self.parse_osc_string(byte),
            ParserState::DcsEntry => {
                // DCS暂不完整支持
                if byte == 0x9C || byte == 0x07 {
                    self.state = ParserState::Ground;
                }
                ParseResult::NeedMore
            }
        }
    }

    /// 解析字节序列
    pub fn parse(&mut self, data: &[u8]) -> Vec<ParseResult> {
        let mut results = Vec::with_capacity(data.len());
        for &byte in data {
            let result = self.parse_byte(byte);
            match result {
                ParseResult::NeedMore => {}
                _ => results.push(result),
            }
        }
        results
    }

    fn parse_ground(&mut self, byte: u8) -> ParseResult {
        match byte {
            // C0控制字符
            0x07 => ParseResult::Control(ControlChar::Bell),
            0x08 => ParseResult::Control(ControlChar::Backspace),
            0x09 => ParseResult::Control(ControlChar::Tab),
            0x0A => ParseResult::Control(ControlChar::LineFeed),
            0x0B => ParseResult::Control(ControlChar::VerticalTab),
            0x0C => ParseResult::Control(ControlChar::FormFeed),
            0x0D => ParseResult::Control(ControlChar::CarriageReturn),
            // ESC开始转义序列
            0x1B => {
                self.state = ParserState::Escape;
                ParseResult::NeedMore
            }
            // 可打印字符
            0x20..=0x7E => ParseResult::Print(byte as char),
            // UTF-8多字节字符的第一个字节
            0xC0..=0xFF => ParseResult::Print(byte as char), // 简化处理
            // 忽略其他控制字符
            _ => ParseResult::NeedMore,
        }
    }

    fn parse_escape(&mut self, byte: u8) -> ParseResult {
        match byte {
            // CSI序列 (ESC [)
            b'[' => {
                self.state = ParserState::CsiEntry;
                self.params.clear();
                self.current_param = 0;
                self.intermediates.clear();
                ParseResult::NeedMore
            }
            // OSC序列 (ESC ])
            b']' => {
                self.state = ParserState::OscString;
                self.osc_string.clear();
                ParseResult::NeedMore
            }
            // DCS序列 (ESC P)
            b'P' => {
                self.state = ParserState::DcsEntry;
                ParseResult::NeedMore
            }
            // 保存光标 (ESC 7)
            b'7' => {
                self.state = ParserState::Ground;
                ParseResult::Csi(CsiCommand::SaveCursor)
            }
            // 恢复光标 (ESC 8)
            b'8' => {
                self.state = ParserState::Ground;
                ParseResult::Csi(CsiCommand::RestoreCursor)
            }
            // 其他ESC序列暂不支持
            _ => {
                self.state = ParserState::Ground;
                ParseResult::Invalid
            }
        }
    }

    fn parse_csi_entry(&mut self, byte: u8) -> ParseResult {
        match byte {
            // 参数字节
            b'0'..=b'9' => {
                self.current_param = (byte - b'0') as u16;
                self.state = ParserState::CsiParam;
                ParseResult::NeedMore
            }
            // 分隔符
            b';' => {
                self.params.push(0);
                self.state = ParserState::CsiParam;
                ParseResult::NeedMore
            }
            // 中间字节
            b' '..=b'/' => {
                self.intermediates.push(byte);
                self.state = ParserState::CsiIntermediate;
                ParseResult::NeedMore
            }
            // 私有参数标记
            b'?' | b'>' | b'<' | b'=' => {
                self.intermediates.push(byte);
                self.state = ParserState::CsiParam;
                ParseResult::NeedMore
            }
            // 最终字节
            b'@'..=b'~' => self.execute_csi(byte as char),
            _ => {
                self.state = ParserState::Ground;
                ParseResult::Invalid
            }
        }
    }

    fn parse_csi_param(&mut self, byte: u8) -> ParseResult {
        match byte {
            // 数字
            b'0'..=b'9' => {
                self.current_param = self.current_param.saturating_mul(10)
                    .saturating_add((byte - b'0') as u16);
                ParseResult::NeedMore
            }
            // 分隔符
            b';' => {
                self.params.push(self.current_param);
                self.current_param = 0;
                ParseResult::NeedMore
            }
            // 中间字节
            b' '..=b'/' => {
                self.params.push(self.current_param);
                self.current_param = 0;
                self.intermediates.push(byte);
                self.state = ParserState::CsiIntermediate;
                ParseResult::NeedMore
            }
            // 最终字节
            b'@'..=b'~' => {
                self.params.push(self.current_param);
                self.current_param = 0;
                self.execute_csi(byte as char)
            }
            _ => {
                self.state = ParserState::Ground;
                ParseResult::Invalid
            }
        }
    }

    fn parse_csi_intermediate(&mut self, byte: u8) -> ParseResult {
        match byte {
            b' '..=b'/' => {
                self.intermediates.push(byte);
                ParseResult::NeedMore
            }
            b'@'..=b'~' => self.execute_csi(byte as char),
            _ => {
                self.state = ParserState::Ground;
                ParseResult::Invalid
            }
        }
    }

    fn parse_osc_string(&mut self, byte: u8) -> ParseResult {
        match byte {
            // BEL终止
            0x07 => {
                self.state = ParserState::Ground;
                ParseResult::Osc(std::mem::take(&mut self.osc_string))
            }
            // ESC \ (ST)终止
            0x1B => {
                // 需要等待\字符
                ParseResult::NeedMore
            }
            // 普通字符
            0x20..=0x7E => {
                self.osc_string.push(byte as char);
                ParseResult::NeedMore
            }
            _ => ParseResult::NeedMore,
        }
    }

    fn execute_csi(&mut self, final_byte: char) -> ParseResult {
        self.state = ParserState::Ground;
        let params = std::mem::take(&mut self.params);
        let intermediates = std::mem::take(&mut self.intermediates);

        // 检查私有参数标记
        let is_private = intermediates.first() == Some(&b'?');

        let cmd = match final_byte {
            // 光标移动
            'A' => CsiCommand::CursorUp(params.first().copied().unwrap_or(1).max(1)),
            'B' => CsiCommand::CursorDown(params.first().copied().unwrap_or(1).max(1)),
            'C' => CsiCommand::CursorForward(params.first().copied().unwrap_or(1).max(1)),
            'D' => CsiCommand::CursorBack(params.first().copied().unwrap_or(1).max(1)),
            'H' | 'f' => {
                let row = params.first().copied().unwrap_or(1).max(1);
                let col = params.get(1).copied().unwrap_or(1).max(1);
                CsiCommand::CursorPosition { row, col }
            }
            // 清除
            'J' => {
                let mode = match params.first().copied().unwrap_or(0) {
                    1 => EraseMode::ToBeginning,
                    2 => EraseMode::All,
                    _ => EraseMode::ToEnd,
                };
                CsiCommand::EraseDisplay(mode)
            }
            'K' => {
                let mode = match params.first().copied().unwrap_or(0) {
                    1 => EraseMode::ToBeginning,
                    2 => EraseMode::All,
                    _ => EraseMode::ToEnd,
                };
                CsiCommand::EraseLine(mode)
            }
            // SGR (图形属性)
            'm' => CsiCommand::SetGraphicRendition(self.parse_sgr(&params)),
            // 滚动区域
            'r' => {
                let top = params.first().copied().unwrap_or(1);
                let bottom = params.get(1).copied().unwrap_or(0);
                CsiCommand::SetScrollRegion { top, bottom }
            }
            // 插入/删除
            'L' => CsiCommand::InsertLines(params.first().copied().unwrap_or(1).max(1)),
            'M' => CsiCommand::DeleteLines(params.first().copied().unwrap_or(1).max(1)),
            '@' => CsiCommand::InsertChars(params.first().copied().unwrap_or(1).max(1)),
            'P' => CsiCommand::DeleteChars(params.first().copied().unwrap_or(1).max(1)),
            // 私有序列
            'h' if is_private => {
                if params.first() == Some(&25) {
                    CsiCommand::SetCursorVisible(true)
                } else {
                    CsiCommand::Unknown(final_byte, params)
                }
            }
            'l' if is_private => {
                if params.first() == Some(&25) {
                    CsiCommand::SetCursorVisible(false)
                } else {
                    CsiCommand::Unknown(final_byte, params)
                }
            }
            // 保存/恢复光标
            's' => CsiCommand::SaveCursor,
            'u' => CsiCommand::RestoreCursor,
            // 设备状态报告
            'n' => CsiCommand::DeviceStatusReport,
            // 未知命令
            _ => CsiCommand::Unknown(final_byte, params),
        };

        ParseResult::Csi(cmd)
    }

    fn parse_sgr(&self, params: &[u16]) -> Vec<SgrParam> {
        let mut result = Vec::new();
        let mut i = 0;

        if params.is_empty() {
            return vec![SgrParam::Reset];
        }

        while i < params.len() {
            let param = params[i];
            match param {
                0 => result.push(SgrParam::Reset),
                1 => result.push(SgrParam::Bold),
                2 => result.push(SgrParam::Dim),
                3 => result.push(SgrParam::Italic),
                4 => result.push(SgrParam::Underline),
                5 => result.push(SgrParam::Blink),
                7 => result.push(SgrParam::Reverse),
                8 => result.push(SgrParam::Hidden),
                9 => result.push(SgrParam::Strikethrough),
                21 | 22 => result.push(SgrParam::NoBold),
                23 => result.push(SgrParam::NoItalic),
                24 => result.push(SgrParam::NoUnderline),
                25 => result.push(SgrParam::NoBlink),
                27 => result.push(SgrParam::NoReverse),
                28 => result.push(SgrParam::NoHidden),
                29 => result.push(SgrParam::NoStrikethrough),
                // 标准前景色 (30-37)
                30..=37 => result.push(SgrParam::ForegroundColor(Color::Ansi((param - 30) as u8))),
                // 256色/RGB前景色 (38)
                38 => {
                    if let Some(color) = self.parse_extended_color(params, &mut i) {
                        result.push(SgrParam::ForegroundColor(color));
                    }
                }
                // 默认前景色
                39 => result.push(SgrParam::DefaultForeground),
                // 标准背景色 (40-47)
                40..=47 => result.push(SgrParam::BackgroundColor(Color::Ansi((param - 40) as u8))),
                // 256色/RGB背景色 (48)
                48 => {
                    if let Some(color) = self.parse_extended_color(params, &mut i) {
                        result.push(SgrParam::BackgroundColor(color));
                    }
                }
                // 默认背景色
                49 => result.push(SgrParam::DefaultBackground),
                // 高亮前景色 (90-97)
                90..=97 => result.push(SgrParam::ForegroundColor(Color::Ansi((param - 90 + 8) as u8))),
                // 高亮背景色 (100-107)
                100..=107 => result.push(SgrParam::BackgroundColor(Color::Ansi((param - 100 + 8) as u8))),
                _ => {}
            }
            i += 1;
        }

        result
    }

    fn parse_extended_color(&self, params: &[u16], i: &mut usize) -> Option<Color> {
        if *i + 1 >= params.len() {
            return None;
        }

        let color_type = params[*i + 1];
        match color_type {
            // 256色
            5 => {
                if *i + 2 < params.len() {
                    *i += 2;
                    Some(Color::Indexed(params[*i] as u8))
                } else {
                    None
                }
            }
            // RGB真彩色
            2 => {
                if *i + 4 < params.len() {
                    let r = params[*i + 2] as u8;
                    let g = params[*i + 3] as u8;
                    let b = params[*i + 4] as u8;
                    *i += 4;
                    Some(Color::Rgb(r, g, b))
                } else {
                    None
                }
            }
            _ => None,
        }
    }
}

impl Default for AnsiParser {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_plain_text() {
        let mut parser = AnsiParser::new();
        let results = parser.parse(b"Hello");
        assert_eq!(results.len(), 5);
    }

    #[test]
    fn test_parse_cursor_up() {
        let mut parser = AnsiParser::new();
        let results = parser.parse(b"\x1b[5A");
        assert_eq!(results.len(), 1);
        match &results[0] {
            ParseResult::Csi(CsiCommand::CursorUp(n)) => assert_eq!(*n, 5),
            _ => panic!("Expected CursorUp"),
        }
    }

    #[test]
    fn test_parse_sgr_reset() {
        let mut parser = AnsiParser::new();
        let results = parser.parse(b"\x1b[0m");
        assert_eq!(results.len(), 1);
        match &results[0] {
            ParseResult::Csi(CsiCommand::SetGraphicRendition(params)) => {
                assert_eq!(params.len(), 1);
                assert_eq!(params[0], SgrParam::Reset);
            }
            _ => panic!("Expected SetGraphicRendition"),
        }
    }

    #[test]
    fn test_parse_sgr_bold_red() {
        let mut parser = AnsiParser::new();
        let results = parser.parse(b"\x1b[1;31m");
        assert_eq!(results.len(), 1);
        match &results[0] {
            ParseResult::Csi(CsiCommand::SetGraphicRendition(params)) => {
                assert_eq!(params.len(), 2);
                assert_eq!(params[0], SgrParam::Bold);
                assert_eq!(params[1], SgrParam::ForegroundColor(Color::Ansi(1)));
            }
            _ => panic!("Expected SetGraphicRendition"),
        }
    }

    #[test]
    fn test_parse_control_chars() {
        let mut parser = AnsiParser::new();
        let results = parser.parse(b"\n\r");
        assert_eq!(results.len(), 2);
        match &results[0] {
            ParseResult::Control(ControlChar::LineFeed) => {}
            _ => panic!("Expected LineFeed"),
        }
        match &results[1] {
            ParseResult::Control(ControlChar::CarriageReturn) => {}
            _ => panic!("Expected CarriageReturn"),
        }
    }
}