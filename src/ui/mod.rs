//! UI渲染层 (GPUI Elements)
//! 提供终端UI组件和渲染功能

pub mod theme;
pub mod text_render;
pub mod cursor;
pub mod components;

pub use theme::{Theme, ThemeManager, Color, TerminalPalette, UiColors, FontSettings};
pub use text_render::{TextRenderer, CellRenderData, ScreenRenderData, TextRun, SelectionRenderData};
pub use cursor::{CursorState, CursorStyle, CursorRenderer, CursorRenderData};
pub use components::{
    Titlebar, Tab, TitlebarRenderData,
    Statusbar, StatusItem, StatusbarRenderData,
    SearchBox, SearchBoxRenderData, SearchEngine,
    AutocompleteMenu, AutocompleteMenuRenderData,
};