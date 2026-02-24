//! Pane布局计算
//! 管理Pane在屏幕上的位置和大小

/// 布局区域（像素或字符单位）
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl Rect {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self { x, y, width, height }
    }

    /// 从原点创建
    pub fn from_size(width: f32, height: f32) -> Self {
        Self { x: 0.0, y: 0.0, width, height }
    }

    /// 获取右边界
    pub fn right(&self) -> f32 {
        self.x + self.width
    }

    /// 获取底边界
    pub fn bottom(&self) -> f32 {
        self.y + self.height
    }

    /// 获取中心点
    pub fn center(&self) -> (f32, f32) {
        (self.x + self.width / 2.0, self.y + self.height / 2.0)
    }

    /// 水平分割成两个区域
    pub fn split_horizontal(&self, ratio: f32) -> (Rect, Rect) {
        let left_width = self.width * ratio;
        let left = Rect::new(self.x, self.y, left_width, self.height);
        let right = Rect::new(self.x + left_width, self.y, self.width - left_width, self.height);
        (left, right)
    }

    /// 垂直分割成两个区域
    pub fn split_vertical(&self, ratio: f32) -> (Rect, Rect) {
        let top_height = self.height * ratio;
        let top = Rect::new(self.x, self.y, self.width, top_height);
        let bottom = Rect::new(self.x, self.y + top_height, self.width, self.height - top_height);
        (top, bottom)
    }

    /// 检查点是否在区域内
    pub fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.x && x < self.right() && y >= self.y && y < self.bottom()
    }

    /// 内缩边距
    pub fn inset(&self, margin: f32) -> Rect {
        Rect::new(
            self.x + margin,
            self.y + margin,
            (self.width - margin * 2.0).max(0.0),
            (self.height - margin * 2.0).max(0.0),
        )
    }
}

impl Default for Rect {
    fn default() -> Self {
        Self { x: 0.0, y: 0.0, width: 0.0, height: 0.0 }
    }
}

/// 布局计算器
pub struct LayoutCalculator {
    /// 字符宽度（像素）
    pub char_width: f32,
    /// 字符高度（像素）
    pub char_height: f32,
    /// Pane之间的边距
    pub pane_margin: f32,
}

impl LayoutCalculator {
    pub fn new(char_width: f32, char_height: f32) -> Self {
        Self {
            char_width,
            char_height,
            pane_margin: 1.0,
        }
    }

    /// 计算区域可容纳的终端行列数
    pub fn terminal_size(&self, rect: &Rect) -> (u16, u16) {
        let cols = (rect.width / self.char_width).floor() as u16;
        let rows = (rect.height / self.char_height).floor() as u16;
        (rows.max(1), cols.max(1))
    }

    /// 根据行列数计算所需像素大小
    pub fn pixel_size(&self, rows: u16, cols: u16) -> (f32, f32) {
        let width = cols as f32 * self.char_width;
        let height = rows as f32 * self.char_height;
        (width, height)
    }
}

impl Default for LayoutCalculator {
    fn default() -> Self {
        // 默认使用等宽字体的常见尺寸
        Self::new(8.0, 16.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rect_split_horizontal() {
        let rect = Rect::from_size(100.0, 50.0);
        let (left, right) = rect.split_horizontal(0.5);

        assert_eq!(left.width, 50.0);
        assert_eq!(right.width, 50.0);
        assert_eq!(left.x, 0.0);
        assert_eq!(right.x, 50.0);
    }

    #[test]
    fn test_rect_split_vertical() {
        let rect = Rect::from_size(100.0, 50.0);
        let (top, bottom) = rect.split_vertical(0.5);

        assert_eq!(top.height, 25.0);
        assert_eq!(bottom.height, 25.0);
        assert_eq!(top.y, 0.0);
        assert_eq!(bottom.y, 25.0);
    }

    #[test]
    fn test_terminal_size_calculation() {
        let calc = LayoutCalculator::new(10.0, 20.0);
        let rect = Rect::from_size(800.0, 480.0);
        let (rows, cols) = calc.terminal_size(&rect);

        assert_eq!(cols, 80);
        assert_eq!(rows, 24);
    }
}