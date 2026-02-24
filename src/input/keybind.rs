//! 快捷键绑定和映射系统

use std::collections::HashMap;

/// 修饰键
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct Modifiers {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub meta: bool,  // Cmd on macOS, Win on Windows
}

impl Modifiers {
    pub fn none() -> Self {
        Self::default()
    }

    pub fn ctrl() -> Self {
        Self { ctrl: true, ..Default::default() }
    }

    pub fn alt() -> Self {
        Self { alt: true, ..Default::default() }
    }

    pub fn shift() -> Self {
        Self { shift: true, ..Default::default() }
    }

    pub fn meta() -> Self {
        Self { meta: true, ..Default::default() }
    }

    pub fn ctrl_shift() -> Self {
        Self { ctrl: true, shift: true, ..Default::default() }
    }

    pub fn ctrl_alt() -> Self {
        Self { ctrl: true, alt: true, ..Default::default() }
    }

    pub fn is_empty(&self) -> bool {
        !self.ctrl && !self.alt && !self.shift && !self.meta
    }
}

/// 按键码
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum KeyCode {
    // 字母键
    A, B, C, D, E, F, G, H, I, J, K, L, M,
    N, O, P, Q, R, S, T, U, V, W, X, Y, Z,

    // 数字键
    Key0, Key1, Key2, Key3, Key4, Key5, Key6, Key7, Key8, Key9,

    // 功能键
    F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12,

    // 特殊键
    Escape,
    Tab,
    Backspace,
    Enter,
    Space,
    Insert,
    Delete,
    Home,
    End,
    PageUp,
    PageDown,

    // 方向键
    Up,
    Down,
    Left,
    Right,

    // 符号键
    Minus,
    Equal,
    BracketLeft,
    BracketRight,
    Backslash,
    Semicolon,
    Quote,
    Comma,
    Period,
    Slash,
    Grave,

    // 其他
    Unknown,
}

impl KeyCode {
    /// 从字符创建KeyCode
    pub fn from_char(c: char) -> Self {
        match c.to_ascii_lowercase() {
            'a' => KeyCode::A, 'b' => KeyCode::B, 'c' => KeyCode::C,
            'd' => KeyCode::D, 'e' => KeyCode::E, 'f' => KeyCode::F,
            'g' => KeyCode::G, 'h' => KeyCode::H, 'i' => KeyCode::I,
            'j' => KeyCode::J, 'k' => KeyCode::K, 'l' => KeyCode::L,
            'm' => KeyCode::M, 'n' => KeyCode::N, 'o' => KeyCode::O,
            'p' => KeyCode::P, 'q' => KeyCode::Q, 'r' => KeyCode::R,
            's' => KeyCode::S, 't' => KeyCode::T, 'u' => KeyCode::U,
            'v' => KeyCode::V, 'w' => KeyCode::W, 'x' => KeyCode::X,
            'y' => KeyCode::Y, 'z' => KeyCode::Z,
            '0' => KeyCode::Key0, '1' => KeyCode::Key1, '2' => KeyCode::Key2,
            '3' => KeyCode::Key3, '4' => KeyCode::Key4, '5' => KeyCode::Key5,
            '6' => KeyCode::Key6, '7' => KeyCode::Key7, '8' => KeyCode::Key8,
            '9' => KeyCode::Key9,
            '-' => KeyCode::Minus, '=' => KeyCode::Equal,
            '[' => KeyCode::BracketLeft, ']' => KeyCode::BracketRight,
            '\\' => KeyCode::Backslash, ';' => KeyCode::Semicolon,
            '\'' => KeyCode::Quote, ',' => KeyCode::Comma,
            '.' => KeyCode::Period, '/' => KeyCode::Slash,
            '`' => KeyCode::Grave,
            _ => KeyCode::Unknown,
        }
    }
}

/// 按键组合
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct KeyBinding {
    pub key: KeyCode,
    pub modifiers: Modifiers,
}

impl KeyBinding {
    pub fn new(key: KeyCode, modifiers: Modifiers) -> Self {
        Self { key, modifiers }
    }

    pub fn key(key: KeyCode) -> Self {
        Self { key, modifiers: Modifiers::none() }
    }

    pub fn ctrl(key: KeyCode) -> Self {
        Self { key, modifiers: Modifiers::ctrl() }
    }

    pub fn alt(key: KeyCode) -> Self {
        Self { key, modifiers: Modifiers::alt() }
    }

    pub fn shift(key: KeyCode) -> Self {
        Self { key, modifiers: Modifiers::shift() }
    }

    pub fn ctrl_shift(key: KeyCode) -> Self {
        Self { key, modifiers: Modifiers::ctrl_shift() }
    }

    /// 从字符串解析快捷键（如 "Ctrl+D", "Alt+Enter"）
    pub fn parse(s: &str) -> Option<Self> {
        let parts: Vec<&str> = s.split('+').map(|p| p.trim()).collect();
        if parts.is_empty() {
            return None;
        }

        let mut modifiers = Modifiers::none();
        let mut key = KeyCode::Unknown;

        for part in parts {
            match part.to_lowercase().as_str() {
                "ctrl" | "control" => modifiers.ctrl = true,
                "alt" | "option" => modifiers.alt = true,
                "shift" => modifiers.shift = true,
                "meta" | "cmd" | "command" | "win" => modifiers.meta = true,
                "escape" | "esc" => key = KeyCode::Escape,
                "tab" => key = KeyCode::Tab,
                "backspace" => key = KeyCode::Backspace,
                "enter" | "return" => key = KeyCode::Enter,
                "space" => key = KeyCode::Space,
                "insert" => key = KeyCode::Insert,
                "delete" | "del" => key = KeyCode::Delete,
                "home" => key = KeyCode::Home,
                "end" => key = KeyCode::End,
                "pageup" => key = KeyCode::PageUp,
                "pagedown" => key = KeyCode::PageDown,
                "up" => key = KeyCode::Up,
                "down" => key = KeyCode::Down,
                "left" => key = KeyCode::Left,
                "right" => key = KeyCode::Right,
                "f1" => key = KeyCode::F1, "f2" => key = KeyCode::F2,
                "f3" => key = KeyCode::F3, "f4" => key = KeyCode::F4,
                "f5" => key = KeyCode::F5, "f6" => key = KeyCode::F6,
                "f7" => key = KeyCode::F7, "f8" => key = KeyCode::F8,
                "f9" => key = KeyCode::F9, "f10" => key = KeyCode::F10,
                "f11" => key = KeyCode::F11, "f12" => key = KeyCode::F12,
                s if s.len() == 1 => key = KeyCode::from_char(s.chars().next().unwrap()),
                _ => {}
            }
        }

        if key == KeyCode::Unknown {
            None
        } else {
            Some(Self { key, modifiers })
        }
    }
}

/// 命令动作
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    // Pane操作
    SplitHorizontal,
    SplitVertical,
    ClosePane,
    FocusNext,
    FocusPrev,
    FocusLeft,
    FocusRight,
    FocusUp,
    FocusDown,
    ResizeGrow,
    ResizeShrink,
    SwapPane,

    // 终端操作
    Copy,
    Paste,
    Clear,
    ScrollUp,
    ScrollDown,
    ScrollPageUp,
    ScrollPageDown,
    ScrollToTop,
    ScrollToBottom,

    // 搜索
    Search,
    SearchNext,
    SearchPrev,

    // 应用操作
    NewWindow,
    CloseWindow,
    Quit,
    ToggleFullscreen,
    ZoomIn,
    ZoomOut,
    ResetZoom,

    // 自动补全
    TriggerAutocomplete,
    AcceptAutocomplete,
    DismissAutocomplete,

    // 自定义命令
    Custom(String),
}

/// 快捷键管理器
pub struct KeybindManager {
    /// 快捷键到动作的映射
    bindings: HashMap<KeyBinding, Action>,
    /// 是否启用
    enabled: bool,
}

impl KeybindManager {
    pub fn new() -> Self {
        let mut manager = Self {
            bindings: HashMap::new(),
            enabled: true,
        };
        manager.load_defaults();
        manager
    }

    /// 加载默认快捷键
    fn load_defaults(&mut self) {
        // Pane操作
        self.bind(KeyBinding::ctrl(KeyCode::D), Action::SplitHorizontal);
        self.bind(KeyBinding::ctrl_shift(KeyCode::D), Action::SplitVertical);
        self.bind(KeyBinding::ctrl(KeyCode::W), Action::ClosePane);
        self.bind(KeyBinding::ctrl(KeyCode::Tab), Action::FocusNext);
        self.bind(KeyBinding::ctrl_shift(KeyCode::Tab), Action::FocusPrev);
        self.bind(KeyBinding::alt(KeyCode::Left), Action::FocusLeft);
        self.bind(KeyBinding::alt(KeyCode::Right), Action::FocusRight);
        self.bind(KeyBinding::alt(KeyCode::Up), Action::FocusUp);
        self.bind(KeyBinding::alt(KeyCode::Down), Action::FocusDown);
        self.bind(KeyBinding::ctrl(KeyCode::Equal), Action::ResizeGrow);
        self.bind(KeyBinding::ctrl(KeyCode::Minus), Action::ResizeShrink);

        // 终端操作
        self.bind(KeyBinding::ctrl_shift(KeyCode::C), Action::Copy);
        self.bind(KeyBinding::ctrl_shift(KeyCode::V), Action::Paste);
        self.bind(KeyBinding::ctrl(KeyCode::L), Action::Clear);
        self.bind(KeyBinding::shift(KeyCode::PageUp), Action::ScrollPageUp);
        self.bind(KeyBinding::shift(KeyCode::PageDown), Action::ScrollPageDown);
        self.bind(KeyBinding::shift(KeyCode::Home), Action::ScrollToTop);
        self.bind(KeyBinding::shift(KeyCode::End), Action::ScrollToBottom);

        // 搜索
        self.bind(KeyBinding::ctrl(KeyCode::F), Action::Search);
        self.bind(KeyBinding::key(KeyCode::F3), Action::SearchNext);
        self.bind(KeyBinding::shift(KeyCode::F3), Action::SearchPrev);

        // 应用操作
        self.bind(KeyBinding::ctrl_shift(KeyCode::N), Action::NewWindow);
        self.bind(KeyBinding::ctrl(KeyCode::Q), Action::Quit);
        self.bind(KeyBinding::key(KeyCode::F11), Action::ToggleFullscreen);
        self.bind(KeyBinding::ctrl(KeyCode::Key0), Action::ResetZoom);

        // 自动补全
        self.bind(KeyBinding::key(KeyCode::Tab), Action::TriggerAutocomplete);
        self.bind(KeyBinding::key(KeyCode::Escape), Action::DismissAutocomplete);
    }

    /// 绑定快捷键
    pub fn bind(&mut self, binding: KeyBinding, action: Action) {
        self.bindings.insert(binding, action);
    }

    /// 解绑快捷键
    pub fn unbind(&mut self, binding: &KeyBinding) {
        self.bindings.remove(binding);
    }

    /// 查找快捷键对应的动作
    pub fn lookup(&self, binding: &KeyBinding) -> Option<&Action> {
        if self.enabled {
            self.bindings.get(binding)
        } else {
            None
        }
    }

    /// 从字符串解析并查找
    pub fn lookup_str(&self, s: &str) -> Option<&Action> {
        KeyBinding::parse(s).and_then(|b| self.lookup(&b))
    }

    /// 启用/禁用快捷键
    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    /// 是否启用
    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    /// 获取所有绑定
    pub fn all_bindings(&self) -> &HashMap<KeyBinding, Action> {
        &self.bindings
    }

    /// 清除所有绑定
    pub fn clear(&mut self) {
        self.bindings.clear();
    }

    /// 从配置加载绑定
    pub fn load_from_config(&mut self, config: &[(String, String)]) {
        for (key_str, action_str) in config {
            if let Some(binding) = KeyBinding::parse(key_str) {
                let action = match action_str.as_str() {
                    "split:horizontal" => Action::SplitHorizontal,
                    "split:vertical" => Action::SplitVertical,
                    "pane:close" => Action::ClosePane,
                    "pane:next" => Action::FocusNext,
                    "pane:prev" => Action::FocusPrev,
                    "pane:left" => Action::FocusLeft,
                    "pane:right" => Action::FocusRight,
                    "pane:up" => Action::FocusUp,
                    "pane:down" => Action::FocusDown,
                    "resize:grow" => Action::ResizeGrow,
                    "resize:shrink" => Action::ResizeShrink,
                    "edit:copy" => Action::Copy,
                    "edit:paste" => Action::Paste,
                    "edit:clear" => Action::Clear,
                    "search:open" => Action::Search,
                    "search:next" => Action::SearchNext,
                    "search:prev" => Action::SearchPrev,
                    "window:new" => Action::NewWindow,
                    "window:close" => Action::CloseWindow,
                    "app:quit" => Action::Quit,
                    "app:fullscreen" => Action::ToggleFullscreen,
                    "zoom:in" => Action::ZoomIn,
                    "zoom:out" => Action::ZoomOut,
                    "zoom:reset" => Action::ResetZoom,
                    "autocomplete:trigger" => Action::TriggerAutocomplete,
                    "autocomplete:accept" => Action::AcceptAutocomplete,
                    "autocomplete:dismiss" => Action::DismissAutocomplete,
                    s => Action::Custom(s.to_string()),
                };
                self.bind(binding, action);
            }
        }
    }
}

impl Default for KeybindManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_keybinding() {
        let kb = KeyBinding::parse("Ctrl+D").unwrap();
        assert_eq!(kb.key, KeyCode::D);
        assert!(kb.modifiers.ctrl);
        assert!(!kb.modifiers.alt);
    }

    #[test]
    fn test_parse_keybinding_multiple_modifiers() {
        let kb = KeyBinding::parse("Ctrl+Shift+C").unwrap();
        assert_eq!(kb.key, KeyCode::C);
        assert!(kb.modifiers.ctrl);
        assert!(kb.modifiers.shift);
    }

    #[test]
    fn test_parse_keybinding_special_key() {
        let kb = KeyBinding::parse("Alt+Enter").unwrap();
        assert_eq!(kb.key, KeyCode::Enter);
        assert!(kb.modifiers.alt);
    }

    #[test]
    fn test_keybind_manager_lookup() {
        let manager = KeybindManager::new();
        let binding = KeyBinding::ctrl(KeyCode::D);
        let action = manager.lookup(&binding);
        assert_eq!(action, Some(&Action::SplitHorizontal));
    }

    #[test]
    fn test_keybind_manager_custom_binding() {
        let mut manager = KeybindManager::new();
        manager.bind(KeyBinding::ctrl(KeyCode::K), Action::Custom("my_action".to_string()));

        let action = manager.lookup(&KeyBinding::ctrl(KeyCode::K));
        assert_eq!(action, Some(&Action::Custom("my_action".to_string())));
    }
}