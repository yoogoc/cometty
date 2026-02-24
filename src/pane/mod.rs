//! Pane系统模块
//! 管理终端窗格的分割、布局和渲染

pub mod pane_tree;
pub mod pane_view;
pub mod split;
pub mod layout;

pub use pane_tree::{PaneTree, PaneNode};
pub use pane_view::{PaneView, PaneId, PaneState, RenderCell};
pub use split::{SplitDirection, NavigationDirection, ResizeDirection, RESIZE_STEP};
pub use layout::{Rect, LayoutCalculator};
