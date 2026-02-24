/// GPUI UI组件
pub mod autocomplete_menu;
pub mod titlebar;
pub mod statusbar;
pub mod search_box;

pub use autocomplete_menu::{AutocompleteMenu, AutocompleteMenuRenderData, MenuItemRenderData};
pub use titlebar::{Titlebar, Tab, TitlebarRenderData, TabRenderData};
pub use statusbar::{Statusbar, StatusItem, StatusbarRenderData};
pub use search_box::{SearchBox, SearchBoxRenderData, SearchEngine, SearchOptions};