//! 分割操作
//! 定义Pane分割的方向和相关操作

/// 分割方向
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SplitDirection {
    /// 水平分割（左右排列）
    #[default]
    Horizontal,
    /// 垂直分割（上下排列）
    Vertical,
}

impl SplitDirection {
    /// 获取相反的分割方向
    pub fn opposite(&self) -> Self {
        match self {
            SplitDirection::Horizontal => SplitDirection::Vertical,
            SplitDirection::Vertical => SplitDirection::Horizontal,
        }
    }

    /// 是否为水平分割
    pub fn is_horizontal(&self) -> bool {
        matches!(self, SplitDirection::Horizontal)
    }

    /// 是否为垂直分割
    pub fn is_vertical(&self) -> bool {
        matches!(self, SplitDirection::Vertical)
    }
}

/// 导航方向（上下左右）
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NavigationDirection {
    Left,
    Right,
    Up,
    Down,
}

impl NavigationDirection {
    /// 获取相反方向
    pub fn opposite(&self) -> Self {
        match self {
            NavigationDirection::Left => NavigationDirection::Right,
            NavigationDirection::Right => NavigationDirection::Left,
            NavigationDirection::Up => NavigationDirection::Down,
            NavigationDirection::Down => NavigationDirection::Up,
        }
    }

    /// 是否为水平方向
    pub fn is_horizontal(&self) -> bool {
        matches!(self, NavigationDirection::Left | NavigationDirection::Right)
    }

    /// 是否为垂直方向
    pub fn is_vertical(&self) -> bool {
        matches!(self, NavigationDirection::Up | NavigationDirection::Down)
    }
}

/// 分割比例调整方向
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResizeDirection {
    /// 增加第一个Pane的大小
    Grow,
    /// 减少第一个Pane的大小
    Shrink,
}

/// 分割比例调整步长
pub const RESIZE_STEP: f32 = 0.05;
pub const MIN_SPLIT_RATIO: f32 = 0.1;
pub const MAX_SPLIT_RATIO: f32 = 0.9;