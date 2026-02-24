/// 输入处理和快捷键
pub mod event_handler;
pub mod keybind;
pub mod mouse_handler;

pub use event_handler::{EventHandler, EventResult, KeyEvent, TextEvent};
pub use keybind::{KeybindManager, KeyBinding, KeyCode, Modifiers, Action};
pub use mouse_handler::{MouseHandler, MouseEvent, MouseButton, MouseEventType, ScrollEvent, Selection};
