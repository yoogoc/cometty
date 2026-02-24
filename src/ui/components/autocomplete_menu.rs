//! 自动补全菜单组件
//! 显示补全候选项列表

use super::super::theme::{Theme, Color};
use crate::autocomplete::{Completion, CompletionKind, MenuState};

/// 自动补全菜单组件
#[derive(Clone, Debug)]
pub struct AutocompleteMenu {
    state: MenuState,
    max_visible: usize,
    scroll_offset: usize,
    width: f32,
    item_height: f32,
    x: f32,
    y: f32,
}

impl AutocompleteMenu {
    pub fn new() -> Self {
        Self {
            state: MenuState::new(),
            max_visible: 10,
            scroll_offset: 0,
            width: 300.0,
            item_height: 24.0,
            x: 0.0,
            y: 0.0,
        }
    }

    pub fn open(&mut self, completions: Vec<Completion>, input: &str, cursor_pos: usize) {
        self.state.open(completions, input, cursor_pos);
        self.scroll_offset = 0;
    }

    pub fn close(&mut self) {
        self.state.close();
        self.scroll_offset = 0;
    }

    pub fn is_visible(&self) -> bool {
        self.state.visible
    }

    pub fn select_next(&mut self) {
        self.state.select_next();
        self.ensure_visible();
    }

    pub fn select_prev(&mut self) {
        self.state.select_prev();
        self.ensure_visible();
    }

    fn ensure_visible(&mut self) {
        let selected = self.state.selected_index;
        if selected < self.scroll_offset {
            self.scroll_offset = selected;
        } else if selected >= self.scroll_offset + self.max_visible {
            self.scroll_offset = selected - self.max_visible + 1;
        }
    }

    pub fn selected(&self) -> Option<&Completion> {
        self.state.selected()
    }

    pub fn count(&self) -> usize {
        self.state.count()
    }

    pub fn set_position(&mut self, x: f32, y: f32) {
        self.x = x;
        self.y = y;
    }

    pub fn height(&self) -> f32 {
        let visible_count = self.count().min(self.max_visible);
        visible_count as f32 * self.item_height + 4.0
    }

    pub fn render_data(&self, theme: &Theme) -> AutocompleteMenuRenderData {
        let visible_start = self.scroll_offset;
        let visible_end = (self.scroll_offset + self.max_visible).min(self.count());

        let items: Vec<MenuItemRenderData> = self.state.completions[visible_start..visible_end]
            .iter()
            .enumerate()
            .map(|(i, completion)| {
                let actual_index = visible_start + i;
                MenuItemRenderData {
                    text: completion.display.clone(),
                    description: completion.description.clone(),
                    icon: kind_to_icon(completion.kind),
                    selected: actual_index == self.state.selected_index,
                }
            })
            .collect();

        AutocompleteMenuRenderData {
            items,
            visible: self.state.visible,
            x: self.x,
            y: self.y,
            width: self.width,
            item_height: self.item_height,
            bg_color: theme.ui.menu_bg,
            fg_color: theme.ui.foreground,
            selection_color: theme.ui.menu_selection,
            border_color: theme.ui.border,
        }
    }
}

impl Default for AutocompleteMenu {
    fn default() -> Self {
        Self::new()
    }
}

fn kind_to_icon(kind: CompletionKind) -> char {
    match kind {
        CompletionKind::Command => '⚙',
        CompletionKind::Builtin => '★',
        CompletionKind::File => '📄',
        CompletionKind::Directory => '📁',
        CompletionKind::History => '⏱',
        CompletionKind::EnvVar => '$',
        CompletionKind::Alias => '→',
        CompletionKind::AiSuggestion => '🤖',
        CompletionKind::Custom => '◆',
    }
}

/// 菜单渲染数据
#[derive(Clone, Debug)]
pub struct AutocompleteMenuRenderData {
    pub items: Vec<MenuItemRenderData>,
    pub visible: bool,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub item_height: f32,
    pub bg_color: Color,
    pub fg_color: Color,
    pub selection_color: Color,
    pub border_color: Color,
}

/// 菜单项渲染数据
#[derive(Clone, Debug)]
pub struct MenuItemRenderData {
    pub text: String,
    pub description: Option<String>,
    pub icon: char,
    pub selected: bool,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::autocomplete::CompletionSource;

    #[test]
    fn test_menu_open_close() {
        let mut menu = AutocompleteMenu::new();
        assert!(!menu.is_visible());

        let completions = vec![
            Completion::new("test".to_string(), CompletionKind::Command, CompletionSource::System),
        ];
        menu.open(completions, "t", 1);
        assert!(menu.is_visible());

        menu.close();
        assert!(!menu.is_visible());
    }
}