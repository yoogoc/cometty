/// 颜色系统（256色/Truecolor）
use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Color {
    /// 标准ANSI颜色 (0-7)
    Ansi(u8),
    /// 256颜色调色板 (0-255)
    Indexed(u8),
    /// RGB真彩色
    Rgb(u8, u8, u8),
}

impl Color {
    pub fn to_hex_string(&self) -> String {
        match self {
            Color::Ansi(idx) => {
                let colors = [
                    "#000000", "#800000", "#008000", "#808000",
                    "#000080", "#800080", "#008080", "#c0c0c0",
                ];
                colors[(*idx as usize).min(7)].to_string()
            }
            Color::Indexed(idx) => {
                // 256色索引到RGB的映射
                self.index_to_rgb(*idx).to_string()
            }
            Color::Rgb(r, g, b) => {
                format!("#{:02x}{:02x}{:02x}", r, g, b)
            }
        }
    }

    fn index_to_rgb(&self, idx: u8) -> String {
        // 简化的256色到RGB映射
        match idx {
            0..=15 => self.to_hex_string(),
            16..=231 => {
                let idx = (idx - 16) as u16;
                let r = 95 + ((idx / 36) * 40) as u8;
                let g = 95 + (((idx % 36) / 6) * 40) as u8;
                let b = 95 + ((idx % 6) * 40) as u8;
                format!("#{:02x}{:02x}{:02x}", r, g, b)
            }
            _ => "#ffffff".to_string(),
        }
    }
}

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_hex_string())
    }
}
