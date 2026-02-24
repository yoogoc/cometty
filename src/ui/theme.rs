//! 主题系统
//! 管理终端颜色、样式和外观配置

use std::collections::HashMap;

/// 颜色值（RGBA）
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    /// 从十六进制字符串解析颜色
    pub fn from_hex(hex: &str) -> Option<Self> {
        let hex = hex.trim_start_matches('#');
        if hex.len() == 6 {
            let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
            let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
            let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
            Some(Self::rgb(r, g, b))
        } else if hex.len() == 8 {
            let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
            let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
            let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
            let a = u8::from_str_radix(&hex[6..8], 16).ok()?;
            Some(Self::rgba(r, g, b, a))
        } else {
            None
        }
    }

    /// 转换为十六进制字符串
    pub fn to_hex(&self) -> String {
        if self.a == 255 {
            format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
        } else {
            format!("#{:02x}{:02x}{:02x}{:02x}", self.r, self.g, self.b, self.a)
        }
    }

    /// 混合两个颜色
    pub fn blend(&self, other: &Color, factor: f32) -> Color {
        let factor = factor.clamp(0.0, 1.0);
        let inv = 1.0 - factor;
        Color::rgba(
            (self.r as f32 * inv + other.r as f32 * factor) as u8,
            (self.g as f32 * inv + other.g as f32 * factor) as u8,
            (self.b as f32 * inv + other.b as f32 * factor) as u8,
            (self.a as f32 * inv + other.a as f32 * factor) as u8,
        )
    }

    /// 调整亮度
    pub fn lighten(&self, amount: f32) -> Color {
        self.blend(&Color::rgb(255, 255, 255), amount)
    }

    pub fn darken(&self, amount: f32) -> Color {
        self.blend(&Color::rgb(0, 0, 0), amount)
    }

    // 预定义颜色
    pub const BLACK: Color = Color::rgb(0, 0, 0);
    pub const WHITE: Color = Color::rgb(255, 255, 255);
    pub const RED: Color = Color::rgb(255, 0, 0);
    pub const GREEN: Color = Color::rgb(0, 255, 0);
    pub const BLUE: Color = Color::rgb(0, 0, 255);
    pub const YELLOW: Color = Color::rgb(255, 255, 0);
    pub const CYAN: Color = Color::rgb(0, 255, 255);
    pub const MAGENTA: Color = Color::rgb(255, 0, 255);
    pub const TRANSPARENT: Color = Color::rgba(0, 0, 0, 0);
}

impl Default for Color {
    fn default() -> Self {
        Self::BLACK
    }
}

/// 终端调色板（ANSI 256色）
#[derive(Clone, Debug)]
pub struct TerminalPalette {
    /// 标准16色
    pub colors: [Color; 16],
    /// 扩展颜色（索引16-255）
    pub extended: [Color; 240],
}

impl TerminalPalette {
    pub fn new() -> Self {
        let mut palette = Self {
            colors: [Color::BLACK; 16],
            extended: [Color::BLACK; 240],
        };
        palette.init_default();
        palette
    }

    fn init_default(&mut self) {
        // 标准8色
        self.colors[0] = Color::rgb(0, 0, 0);       // Black
        self.colors[1] = Color::rgb(205, 49, 49);   // Red
        self.colors[2] = Color::rgb(13, 188, 121);  // Green
        self.colors[3] = Color::rgb(229, 229, 16);  // Yellow
        self.colors[4] = Color::rgb(36, 114, 200);  // Blue
        self.colors[5] = Color::rgb(188, 63, 188);  // Magenta
        self.colors[6] = Color::rgb(17, 168, 205);  // Cyan
        self.colors[7] = Color::rgb(229, 229, 229); // White

        // 高亮8色
        self.colors[8] = Color::rgb(102, 102, 102);  // Bright Black
        self.colors[9] = Color::rgb(241, 76, 76);    // Bright Red
        self.colors[10] = Color::rgb(35, 209, 139);  // Bright Green
        self.colors[11] = Color::rgb(245, 245, 67);  // Bright Yellow
        self.colors[12] = Color::rgb(59, 142, 234);  // Bright Blue
        self.colors[13] = Color::rgb(214, 112, 214); // Bright Magenta
        self.colors[14] = Color::rgb(41, 184, 219);  // Bright Cyan
        self.colors[15] = Color::rgb(255, 255, 255); // Bright White

        // 216色立方体 (6x6x6)
        for r in 0..6 {
            for g in 0..6 {
                for b in 0..6 {
                    let idx = 16 + r * 36 + g * 6 + b;
                    let rv = if r == 0 { 0 } else { 55 + r * 40 };
                    let gv = if g == 0 { 0 } else { 55 + g * 40 };
                    let bv = if b == 0 { 0 } else { 55 + b * 40 };
                    self.extended[idx - 16] = Color::rgb(rv as u8, gv as u8, bv as u8);
                }
            }
        }

        // 24级灰度
        for i in 0..24 {
            let v = (8 + i * 10) as u8;
            self.extended[216 + i] = Color::rgb(v, v, v);
        }
    }

    /// 获取索引对应的颜色
    pub fn get(&self, index: u8) -> Color {
        if index < 16 {
            self.colors[index as usize]
        } else {
            self.extended[(index - 16) as usize]
        }
    }

    /// 设置颜色
    pub fn set(&mut self, index: u8, color: Color) {
        if index < 16 {
            self.colors[index as usize] = color;
        } else if index < 255 {
            self.extended[(index - 16) as usize] = color;
        }
    }
}

impl Default for TerminalPalette {
    fn default() -> Self {
        Self::new()
    }
}

/// 主题
#[derive(Clone, Debug)]
pub struct Theme {
    /// 主题名称
    pub name: String,
    /// 终端调色板
    pub palette: TerminalPalette,
    /// UI颜色
    pub ui: UiColors,
    /// 字体设置
    pub font: FontSettings,
}

/// UI颜色配置
#[derive(Clone, Debug)]
pub struct UiColors {
    /// 背景色
    pub background: Color,
    /// 前景色
    pub foreground: Color,
    /// 光标颜色
    pub cursor: Color,
    /// 选中背景色
    pub selection_bg: Color,
    /// 选中前景色
    pub selection_fg: Color,
    /// 标题栏背景
    pub titlebar_bg: Color,
    /// 标题栏前景
    pub titlebar_fg: Color,
    /// 状态栏背景
    pub statusbar_bg: Color,
    /// 状态栏前景
    pub statusbar_fg: Color,
    /// 边框颜色
    pub border: Color,
    /// 分割线颜色
    pub separator: Color,
    /// 焦点Pane边框
    pub focus_border: Color,
    /// 搜索匹配高亮
    pub search_match: Color,
    /// 自动补全菜单背景
    pub menu_bg: Color,
    /// 自动补全菜单选中项
    pub menu_selection: Color,
}

impl Default for UiColors {
    fn default() -> Self {
        Self {
            background: Color::rgb(30, 30, 30),
            foreground: Color::rgb(212, 212, 212),
            cursor: Color::rgb(255, 255, 255),
            selection_bg: Color::rgba(38, 79, 120, 200),
            selection_fg: Color::rgb(255, 255, 255),
            titlebar_bg: Color::rgb(45, 45, 45),
            titlebar_fg: Color::rgb(204, 204, 204),
            statusbar_bg: Color::rgb(0, 122, 204),
            statusbar_fg: Color::rgb(255, 255, 255),
            border: Color::rgb(60, 60, 60),
            separator: Color::rgb(80, 80, 80),
            focus_border: Color::rgb(0, 122, 204),
            search_match: Color::rgba(255, 200, 0, 100),
            menu_bg: Color::rgb(37, 37, 38),
            menu_selection: Color::rgb(4, 57, 94),
        }
    }
}

/// 字体设置
#[derive(Clone, Debug)]
pub struct FontSettings {
    /// 字体族
    pub family: String,
    /// 字体大小
    pub size: f32,
    /// 行高（相对于字体大小）
    pub line_height: f32,
    /// 字符宽度（等宽字体）
    pub char_width: f32,
    /// 是否使用连字
    pub ligatures: bool,
}

impl Default for FontSettings {
    fn default() -> Self {
        Self {
            family: "Menlo".to_string(),
            size: 14.0,
            line_height: 1.2,
            char_width: 8.4,  // 大约是14pt Menlo的宽度
            ligatures: false,
        }
    }
}

impl Theme {
    /// 创建默认深色主题
    pub fn default_dark() -> Self {
        Self {
            name: "dark".to_string(),
            palette: TerminalPalette::new(),
            ui: UiColors::default(),
            font: FontSettings::default(),
        }
    }

    /// 创建默认浅色主题
    pub fn default_light() -> Self {
        let mut theme = Self::default_dark();
        theme.name = "light".to_string();
        theme.ui.background = Color::rgb(255, 255, 255);
        theme.ui.foreground = Color::rgb(0, 0, 0);
        theme.ui.titlebar_bg = Color::rgb(240, 240, 240);
        theme.ui.titlebar_fg = Color::rgb(51, 51, 51);
        theme.ui.statusbar_bg = Color::rgb(0, 122, 204);
        theme.ui.border = Color::rgb(200, 200, 200);
        theme.ui.separator = Color::rgb(180, 180, 180);
        theme.ui.menu_bg = Color::rgb(243, 243, 243);
        theme.ui.menu_selection = Color::rgb(0, 122, 204);

        // 调整终端调色板以适应浅色背景
        theme.palette.colors[0] = Color::rgb(0, 0, 0);
        theme.palette.colors[7] = Color::rgb(51, 51, 51);

        theme
    }

    /// 从配置加载主题
    pub fn from_config(config: &crate::config::ThemeConfig) -> Self {
        let mut theme = match config.name.as_str() {
            "light" => Self::default_light(),
            _ => Self::default_dark(),
        };

        // 应用自定义颜色
        for (key, value) in &config.colors {
            if let Some(color) = Color::from_hex(value) {
                match key.as_str() {
                    "background" => theme.ui.background = color,
                    "foreground" => theme.ui.foreground = color,
                    "cursor" => theme.ui.cursor = color,
                    "selection" => theme.ui.selection_bg = color,
                    "border" => theme.ui.border = color,
                    "primary" => theme.ui.focus_border = color,
                    _ => {}
                }
            }
        }

        theme
    }

    /// 获取终端颜色
    pub fn terminal_color(&self, index: u8) -> Color {
        self.palette.get(index)
    }

    /// 计算字符高度
    pub fn char_height(&self) -> f32 {
        self.font.size * self.font.line_height
    }
}

/// 主题管理器
pub struct ThemeManager {
    themes: HashMap<String, Theme>,
    current: String,
}

impl ThemeManager {
    pub fn new() -> Self {
        let mut manager = Self {
            themes: HashMap::new(),
            current: "dark".to_string(),
        };

        // 注册内置主题
        manager.register(Theme::default_dark());
        manager.register(Theme::default_light());

        manager
    }

    /// 注册主题
    pub fn register(&mut self, theme: Theme) {
        self.themes.insert(theme.name.clone(), theme);
    }

    /// 设置当前主题
    pub fn set_current(&mut self, name: &str) -> bool {
        if self.themes.contains_key(name) {
            self.current = name.to_string();
            true
        } else {
            false
        }
    }

    /// 获取当前主题
    pub fn current(&self) -> &Theme {
        self.themes.get(&self.current).unwrap_or_else(|| {
            self.themes.get("dark").expect("Default theme not found")
        })
    }

    /// 获取主题列表
    pub fn list(&self) -> Vec<&str> {
        self.themes.keys().map(|s| s.as_str()).collect()
    }
}

impl Default for ThemeManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_color_from_hex() {
        let color = Color::from_hex("#ff0000").unwrap();
        assert_eq!(color.r, 255);
        assert_eq!(color.g, 0);
        assert_eq!(color.b, 0);
    }

    #[test]
    fn test_color_to_hex() {
        let color = Color::rgb(255, 128, 0);
        assert_eq!(color.to_hex(), "#ff8000");
    }

    #[test]
    fn test_palette_256_colors() {
        let palette = TerminalPalette::new();
        // 验证一些关键颜色
        assert_eq!(palette.get(0), Color::rgb(0, 0, 0)); // Black
        assert_eq!(palette.get(1).r, 205); // Red
        assert_eq!(palette.get(15), Color::rgb(255, 255, 255)); // Bright White
    }

    #[test]
    fn test_theme_manager() {
        let mut manager = ThemeManager::new();
        assert!(manager.set_current("light"));
        assert_eq!(manager.current().name, "light");
    }
}