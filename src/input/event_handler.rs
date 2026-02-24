//! GPUI事件处理
//! 处理键盘和输入事件，分发到相应的处理器

use crate::error::AppResult;
use crate::pane::{PaneTree, NavigationDirection, ResizeDirection};
use super::keybind::{KeybindManager, KeyBinding, KeyCode, Modifiers, Action};

/// 键盘事件
#[derive(Clone, Debug)]
pub struct KeyEvent {
    pub key: KeyCode,
    pub modifiers: Modifiers,
    pub is_repeat: bool,
}

impl KeyEvent {
    pub fn new(key: KeyCode, modifiers: Modifiers) -> Self {
        Self {
            key,
            modifiers,
            is_repeat: false,
        }
    }

    pub fn to_binding(&self) -> KeyBinding {
        KeyBinding::new(self.key, self.modifiers)
    }
}

/// 文本输入事件
#[derive(Clone, Debug)]
pub struct TextEvent {
    pub text: String,
}

/// 事件处理结果
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EventResult {
    /// 事件已处理
    Handled,
    /// 事件未处理，应传递给PTY
    PassThrough,
    /// 事件导致了需要重绘的状态变化
    NeedsRedraw,
    /// 请求退出应用
    RequestQuit,
}

/// 事件处理器
pub struct EventHandler {
    keybind_manager: KeybindManager,
    /// 自动补全菜单是否打开
    autocomplete_open: bool,
    /// 搜索框是否打开
    search_open: bool,
}

impl EventHandler {
    pub fn new() -> Self {
        Self {
            keybind_manager: KeybindManager::new(),
            autocomplete_open: false,
            search_open: false,
        }
    }

    /// 获取快捷键管理器引用
    pub fn keybind_manager(&self) -> &KeybindManager {
        &self.keybind_manager
    }

    /// 获取快捷键管理器可变引用
    pub fn keybind_manager_mut(&mut self) -> &mut KeybindManager {
        &mut self.keybind_manager
    }

    /// 处理键盘事件
    pub fn handle_key_event(
        &mut self,
        event: &KeyEvent,
        pane_tree: &mut PaneTree,
    ) -> AppResult<EventResult> {
        let binding = event.to_binding();

        // 查找快捷键动作
        if let Some(action) = self.keybind_manager.lookup(&binding).cloned() {
            return self.execute_action(&action, pane_tree);
        }

        // 如果自动补全打开，处理导航键
        if self.autocomplete_open {
            match event.key {
                KeyCode::Up => return Ok(EventResult::Handled),
                KeyCode::Down => return Ok(EventResult::Handled),
                KeyCode::Enter => {
                    // TODO: 接受自动补全
                    self.autocomplete_open = false;
                    return Ok(EventResult::NeedsRedraw);
                }
                KeyCode::Escape => {
                    self.autocomplete_open = false;
                    return Ok(EventResult::NeedsRedraw);
                }
                _ => {}
            }
        }

        // 未匹配的键盘事件传递给PTY
        Ok(EventResult::PassThrough)
    }

    /// 执行动作
    fn execute_action(
        &mut self,
        action: &Action,
        pane_tree: &mut PaneTree,
    ) -> AppResult<EventResult> {
        match action {
            // Pane操作
            Action::SplitHorizontal => {
                if let Some(id) = pane_tree.focused_pane_id() {
                    let _ = pane_tree.split_pane(id, crate::pane::SplitDirection::Horizontal);
                }
                Ok(EventResult::NeedsRedraw)
            }
            Action::SplitVertical => {
                if let Some(id) = pane_tree.focused_pane_id() {
                    let _ = pane_tree.split_pane(id, crate::pane::SplitDirection::Vertical);
                }
                Ok(EventResult::NeedsRedraw)
            }
            Action::ClosePane => {
                if let Some(id) = pane_tree.focused_pane_id() {
                    let _ = pane_tree.close_pane(id);
                }
                Ok(EventResult::NeedsRedraw)
            }
            Action::FocusNext => {
                pane_tree.focus_next();
                Ok(EventResult::NeedsRedraw)
            }
            Action::FocusPrev => {
                pane_tree.focus_prev();
                Ok(EventResult::NeedsRedraw)
            }
            Action::FocusLeft => {
                pane_tree.navigate_direction(NavigationDirection::Left);
                Ok(EventResult::NeedsRedraw)
            }
            Action::FocusRight => {
                pane_tree.navigate_direction(NavigationDirection::Right);
                Ok(EventResult::NeedsRedraw)
            }
            Action::FocusUp => {
                pane_tree.navigate_direction(NavigationDirection::Up);
                Ok(EventResult::NeedsRedraw)
            }
            Action::FocusDown => {
                pane_tree.navigate_direction(NavigationDirection::Down);
                Ok(EventResult::NeedsRedraw)
            }
            Action::ResizeGrow => {
                pane_tree.resize_focused(ResizeDirection::Grow);
                Ok(EventResult::NeedsRedraw)
            }
            Action::ResizeShrink => {
                pane_tree.resize_focused(ResizeDirection::Shrink);
                Ok(EventResult::NeedsRedraw)
            }
            Action::SwapPane => {
                // TODO: 实现Pane交换UI
                Ok(EventResult::Handled)
            }

            // 终端操作
            Action::Copy => {
                // TODO: 实现复制
                Ok(EventResult::Handled)
            }
            Action::Paste => {
                // TODO: 实现粘贴
                Ok(EventResult::Handled)
            }
            Action::Clear => {
                // TODO: 清除屏幕
                Ok(EventResult::NeedsRedraw)
            }
            Action::ScrollUp | Action::ScrollPageUp => {
                // TODO: 实现滚动
                Ok(EventResult::NeedsRedraw)
            }
            Action::ScrollDown | Action::ScrollPageDown => {
                // TODO: 实现滚动
                Ok(EventResult::NeedsRedraw)
            }
            Action::ScrollToTop => {
                // TODO: 滚动到顶部
                Ok(EventResult::NeedsRedraw)
            }
            Action::ScrollToBottom => {
                // TODO: 滚动到底部
                Ok(EventResult::NeedsRedraw)
            }

            // 搜索
            Action::Search => {
                self.search_open = !self.search_open;
                Ok(EventResult::NeedsRedraw)
            }
            Action::SearchNext | Action::SearchPrev => {
                // TODO: 实现搜索导航
                Ok(EventResult::Handled)
            }

            // 应用操作
            Action::NewWindow => {
                // TODO: 创建新窗口
                Ok(EventResult::Handled)
            }
            Action::CloseWindow => {
                Ok(EventResult::RequestQuit)
            }
            Action::Quit => {
                Ok(EventResult::RequestQuit)
            }
            Action::ToggleFullscreen => {
                // TODO: 切换全屏
                Ok(EventResult::Handled)
            }
            Action::ZoomIn | Action::ZoomOut | Action::ResetZoom => {
                // TODO: 实现缩放
                Ok(EventResult::NeedsRedraw)
            }

            // 自动补全
            Action::TriggerAutocomplete => {
                self.autocomplete_open = true;
                Ok(EventResult::NeedsRedraw)
            }
            Action::AcceptAutocomplete => {
                self.autocomplete_open = false;
                Ok(EventResult::NeedsRedraw)
            }
            Action::DismissAutocomplete => {
                self.autocomplete_open = false;
                Ok(EventResult::NeedsRedraw)
            }

            // 自定义命令
            Action::Custom(cmd) => {
                tracing::debug!("Custom command: {}", cmd);
                Ok(EventResult::Handled)
            }
        }
    }

    /// 处理文本输入事件
    pub fn handle_text_event(
        &mut self,
        event: &TextEvent,
        pane_tree: &mut PaneTree,
    ) -> AppResult<EventResult> {
        // 如果自动补全打开，更新过滤
        if self.autocomplete_open {
            // TODO: 更新自动补全过滤
        }

        // 将文本发送到焦点Pane的PTY
        if let Some(pane) = pane_tree.focused_pane() {
            if let Err(e) = pane.write_input(event.text.as_bytes()) {
                tracing::warn!("Failed to write to PTY: {}", e);
            }
        }

        Ok(EventResult::Handled)
    }

    /// 将按键转换为PTY输入字节
    pub fn key_to_pty_bytes(&self, event: &KeyEvent) -> Option<Vec<u8>> {
        // Ctrl+字母 -> 控制字符
        if event.modifiers.ctrl && !event.modifiers.alt && !event.modifiers.meta {
            let ctrl_code = match event.key {
                KeyCode::A => Some(1),
                KeyCode::B => Some(2),
                KeyCode::C => Some(3),
                KeyCode::D => Some(4),
                KeyCode::E => Some(5),
                KeyCode::F => Some(6),
                KeyCode::G => Some(7),
                KeyCode::H => Some(8),
                KeyCode::I => Some(9),
                KeyCode::J => Some(10),
                KeyCode::K => Some(11),
                KeyCode::L => Some(12),
                KeyCode::M => Some(13),
                KeyCode::N => Some(14),
                KeyCode::O => Some(15),
                KeyCode::P => Some(16),
                KeyCode::Q => Some(17),
                KeyCode::R => Some(18),
                KeyCode::S => Some(19),
                KeyCode::T => Some(20),
                KeyCode::U => Some(21),
                KeyCode::V => Some(22),
                KeyCode::W => Some(23),
                KeyCode::X => Some(24),
                KeyCode::Y => Some(25),
                KeyCode::Z => Some(26),
                KeyCode::BracketLeft => Some(27),  // Ctrl+[ = Escape
                KeyCode::Backslash => Some(28),
                KeyCode::BracketRight => Some(29),
                _ => None,
            };

            if let Some(code) = ctrl_code {
                return Some(vec![code]);
            }
        }

        // 特殊键
        match event.key {
            KeyCode::Enter => Some(vec![13]),  // CR
            KeyCode::Tab => Some(vec![9]),
            KeyCode::Backspace => Some(vec![127]),  // DEL
            KeyCode::Escape => Some(vec![27]),

            // 方向键 (ANSI escape sequences)
            KeyCode::Up => Some(vec![27, 91, 65]),     // ESC[A
            KeyCode::Down => Some(vec![27, 91, 66]),   // ESC[B
            KeyCode::Right => Some(vec![27, 91, 67]),  // ESC[C
            KeyCode::Left => Some(vec![27, 91, 68]),   // ESC[D

            KeyCode::Home => Some(vec![27, 91, 72]),   // ESC[H
            KeyCode::End => Some(vec![27, 91, 70]),    // ESC[F
            KeyCode::Insert => Some(vec![27, 91, 50, 126]),  // ESC[2~
            KeyCode::Delete => Some(vec![27, 91, 51, 126]),  // ESC[3~
            KeyCode::PageUp => Some(vec![27, 91, 53, 126]),  // ESC[5~
            KeyCode::PageDown => Some(vec![27, 91, 54, 126]), // ESC[6~

            // F1-F12
            KeyCode::F1 => Some(vec![27, 79, 80]),
            KeyCode::F2 => Some(vec![27, 79, 81]),
            KeyCode::F3 => Some(vec![27, 79, 82]),
            KeyCode::F4 => Some(vec![27, 79, 83]),
            KeyCode::F5 => Some(vec![27, 91, 49, 53, 126]),
            KeyCode::F6 => Some(vec![27, 91, 49, 55, 126]),
            KeyCode::F7 => Some(vec![27, 91, 49, 56, 126]),
            KeyCode::F8 => Some(vec![27, 91, 49, 57, 126]),
            KeyCode::F9 => Some(vec![27, 91, 50, 48, 126]),
            KeyCode::F10 => Some(vec![27, 91, 50, 49, 126]),
            KeyCode::F11 => Some(vec![27, 91, 50, 51, 126]),
            KeyCode::F12 => Some(vec![27, 91, 50, 52, 126]),

            _ => None,
        }
    }

    /// 自动补全是否打开
    pub fn is_autocomplete_open(&self) -> bool {
        self.autocomplete_open
    }

    /// 搜索框是否打开
    pub fn is_search_open(&self) -> bool {
        self.search_open
    }

    /// 设置自动补全状态
    pub fn set_autocomplete_open(&mut self, open: bool) {
        self.autocomplete_open = open;
    }

    /// 设置搜索框状态
    pub fn set_search_open(&mut self, open: bool) {
        self.search_open = open;
    }
}

impl Default for EventHandler {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_key_event_to_binding() {
        let event = KeyEvent::new(KeyCode::D, Modifiers::ctrl());
        let binding = event.to_binding();
        assert_eq!(binding.key, KeyCode::D);
        assert!(binding.modifiers.ctrl);
    }

    #[test]
    fn test_key_to_pty_bytes_ctrl_c() {
        let handler = EventHandler::new();
        let event = KeyEvent::new(KeyCode::C, Modifiers::ctrl());
        let bytes = handler.key_to_pty_bytes(&event);
        assert_eq!(bytes, Some(vec![3]));  // Ctrl+C = ETX (0x03)
    }

    #[test]
    fn test_key_to_pty_bytes_arrow() {
        let handler = EventHandler::new();
        let event = KeyEvent::new(KeyCode::Up, Modifiers::none());
        let bytes = handler.key_to_pty_bytes(&event);
        assert_eq!(bytes, Some(vec![27, 91, 65]));  // ESC[A
    }

    #[test]
    fn test_handle_split_action() {
        let mut handler = EventHandler::new();
        let mut pane_tree = PaneTree::new();
        pane_tree.create_first_pane_without_pty().unwrap();

        let event = KeyEvent::new(KeyCode::D, Modifiers::ctrl());
        let result = handler.handle_key_event(&event, &mut pane_tree).unwrap();

        assert_eq!(result, EventResult::NeedsRedraw);
        assert_eq!(pane_tree.pane_count(), 2);
    }
}