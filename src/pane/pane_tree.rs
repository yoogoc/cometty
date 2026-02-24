//! Pane树结构管理
//! 支持分割、导航和管理多个Pane

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::error::{AppError, AppResult};
use super::layout::Rect;
use super::pane_view::{PaneId, PaneView};
use super::split::{SplitDirection, NavigationDirection, ResizeDirection, RESIZE_STEP, MIN_SPLIT_RATIO, MAX_SPLIT_RATIO};

/// 全局Pane ID计数器
static PANE_ID_COUNTER: AtomicU64 = AtomicU64::new(1);

/// 生成新的Pane ID
fn next_pane_id() -> PaneId {
    PaneId::new(PANE_ID_COUNTER.fetch_add(1, Ordering::SeqCst))
}

/// Pane树节点
#[derive(Debug)]
pub enum PaneNode {
    /// 叶子节点 - 单个Pane
    Leaf(PaneId),
    /// 分支节点 - 包含两个子节点
    Split {
        direction: SplitDirection,
        /// 分割比例 (0.0 - 1.0)，表示第一个子节点的占比
        ratio: f32,
        /// 第一个子节点（左/上）
        first: Box<PaneNode>,
        /// 第二个子节点（右/下）
        second: Box<PaneNode>,
    },
}

impl PaneNode {
    /// 创建叶子节点
    pub fn leaf(id: PaneId) -> Self {
        PaneNode::Leaf(id)
    }

    /// 创建分割节点
    pub fn split(direction: SplitDirection, ratio: f32, first: PaneNode, second: PaneNode) -> Self {
        PaneNode::Split {
            direction,
            ratio,
            first: Box::new(first),
            second: Box::new(second),
        }
    }

    /// 是否为叶子节点
    pub fn is_leaf(&self) -> bool {
        matches!(self, PaneNode::Leaf(_))
    }

    /// 获取叶子节点的Pane ID
    pub fn pane_id(&self) -> Option<PaneId> {
        match self {
            PaneNode::Leaf(id) => Some(*id),
            _ => None,
        }
    }

    /// 收集所有Pane ID
    pub fn collect_pane_ids(&self) -> Vec<PaneId> {
        match self {
            PaneNode::Leaf(id) => vec![*id],
            PaneNode::Split { first, second, .. } => {
                let mut ids = first.collect_pane_ids();
                ids.extend(second.collect_pane_ids());
                ids
            }
        }
    }

    /// 计算节点包含的Pane数量
    pub fn pane_count(&self) -> usize {
        match self {
            PaneNode::Leaf(_) => 1,
            PaneNode::Split { first, second, .. } => {
                first.pane_count() + second.pane_count()
            }
        }
    }
}

/// Pane树 - 管理所有Pane的布局和生命周期
pub struct PaneTree {
    /// 根节点
    root: Option<PaneNode>,
    /// 所有Pane的存储
    panes: HashMap<PaneId, PaneView>,
    /// 当前焦点Pane
    focused_pane: Option<PaneId>,
    /// 默认终端行数
    default_rows: u16,
    /// 默认终端列数
    default_cols: u16,
}

impl PaneTree {
    pub fn new() -> Self {
        Self {
            root: None,
            panes: HashMap::new(),
            focused_pane: None,
            default_rows: 24,
            default_cols: 80,
        }
    }

    /// 设置默认终端大小
    pub fn set_default_size(&mut self, rows: u16, cols: u16) {
        self.default_rows = rows;
        self.default_cols = cols;
    }

    /// 创建第一个Pane（如果树为空）
    pub fn create_first_pane(&mut self) -> AppResult<PaneId> {
        if self.root.is_some() {
            return Err(AppError::Other("Pane tree already has root".into()));
        }

        let id = next_pane_id();
        let pane = PaneView::with_pty(id, self.default_rows, self.default_cols)?;

        self.panes.insert(id, pane);
        self.root = Some(PaneNode::leaf(id));
        self.focused_pane = Some(id);

        Ok(id)
    }

    /// 创建不带PTY的第一个Pane
    pub fn create_first_pane_without_pty(&mut self) -> AppResult<PaneId> {
        if self.root.is_some() {
            return Err(AppError::Other("Pane tree already has root".into()));
        }

        let id = next_pane_id();
        let pane = PaneView::new(id, self.default_rows, self.default_cols);

        self.panes.insert(id, pane);
        self.root = Some(PaneNode::leaf(id));
        self.focused_pane = Some(id);

        Ok(id)
    }

    /// 分割指定的Pane
    pub fn split_pane(
        &mut self,
        pane_id: PaneId,
        direction: SplitDirection,
    ) -> AppResult<PaneId> {
        self.split_pane_with_ratio(pane_id, direction, 0.5)
    }

    /// 以指定比例分割Pane
    pub fn split_pane_with_ratio(
        &mut self,
        pane_id: PaneId,
        direction: SplitDirection,
        ratio: f32,
    ) -> AppResult<PaneId> {
        // 验证原Pane存在
        if !self.panes.contains_key(&pane_id) {
            return Err(AppError::Other(format!("Pane {:?} not found", pane_id).into()));
        }

        // 创建新Pane
        let new_id = next_pane_id();
        let new_pane = PaneView::with_pty(new_id, self.default_rows, self.default_cols)?;
        self.panes.insert(new_id, new_pane);

        // 更新树结构
        if let Some(root) = self.root.take() {
            self.root = Some(self.split_node(root, pane_id, new_id, direction, ratio));
        }

        Ok(new_id)
    }

    /// 递归查找并分割节点
    fn split_node(
        &self,
        node: PaneNode,
        target_id: PaneId,
        new_id: PaneId,
        direction: SplitDirection,
        ratio: f32,
    ) -> PaneNode {
        match node {
            PaneNode::Leaf(id) if id == target_id => {
                PaneNode::split(
                    direction,
                    ratio,
                    PaneNode::leaf(target_id),
                    PaneNode::leaf(new_id),
                )
            }
            PaneNode::Leaf(id) => PaneNode::Leaf(id),
            PaneNode::Split { direction: d, ratio: r, first, second } => {
                PaneNode::Split {
                    direction: d,
                    ratio: r,
                    first: Box::new(self.split_node(*first, target_id, new_id, direction, ratio)),
                    second: Box::new(self.split_node(*second, target_id, new_id, direction, ratio)),
                }
            }
        }
    }

    /// 关闭Pane
    pub fn close_pane(&mut self, pane_id: PaneId) -> AppResult<()> {
        if !self.panes.contains_key(&pane_id) {
            return Err(AppError::Other(format!("Pane {:?} not found", pane_id).into()));
        }

        // 如果只剩一个Pane，不允许关闭
        if self.panes.len() == 1 {
            return Err(AppError::Other("Cannot close the last pane".into()));
        }

        // 从树中移除
        if let Some(root) = self.root.take() {
            self.root = self.remove_from_node(root, pane_id);
        }

        // 从存储中移除
        self.panes.remove(&pane_id);

        // 如果关闭的是焦点Pane，转移焦点
        if self.focused_pane == Some(pane_id) {
            self.focused_pane = self.panes.keys().next().copied();
        }

        Ok(())
    }

    /// 从节点中移除指定Pane
    fn remove_from_node(&self, node: PaneNode, target_id: PaneId) -> Option<PaneNode> {
        match node {
            PaneNode::Leaf(id) if id == target_id => None,
            PaneNode::Leaf(id) => Some(PaneNode::Leaf(id)),
            PaneNode::Split { first, second, .. } => {
                let first_result = self.remove_from_node(*first, target_id);
                let second_result = self.remove_from_node(*second, target_id);

                match (first_result, second_result) {
                    (None, Some(node)) | (Some(node), None) => Some(node),
                    (Some(f), Some(s)) => Some(PaneNode::split(
                        SplitDirection::Horizontal,
                        0.5,
                        f,
                        s,
                    )),
                    (None, None) => None,
                }
            }
        }
    }

    /// 获取Pane引用
    pub fn get_pane(&self, id: PaneId) -> Option<&PaneView> {
        self.panes.get(&id)
    }

    /// 获取Pane可变引用
    pub fn get_pane_mut(&mut self, id: PaneId) -> Option<&mut PaneView> {
        self.panes.get_mut(&id)
    }

    /// 获取焦点Pane引用
    pub fn focused_pane(&self) -> Option<&PaneView> {
        self.focused_pane.and_then(|id| self.panes.get(&id))
    }

    /// 获取焦点Pane可变引用
    pub fn focused_pane_mut(&mut self) -> Option<&mut PaneView> {
        self.focused_pane.and_then(|id| self.panes.get_mut(&id))
    }

    /// 获取焦点Pane ID
    pub fn focused_pane_id(&self) -> Option<PaneId> {
        self.focused_pane
    }

    /// 设置焦点Pane
    pub fn set_focus(&mut self, id: PaneId) -> AppResult<()> {
        if !self.panes.contains_key(&id) {
            return Err(AppError::Other(format!("Pane {:?} not found", id).into()));
        }

        // 取消之前的焦点
        if let Some(old_id) = self.focused_pane {
            if let Some(pane) = self.panes.get_mut(&old_id) {
                pane.set_focused(false);
            }
        }

        // 设置新焦点
        if let Some(pane) = self.panes.get_mut(&id) {
            pane.set_focused(true);
        }
        self.focused_pane = Some(id);

        Ok(())
    }

    /// 获取所有Pane ID
    pub fn pane_ids(&self) -> Vec<PaneId> {
        self.root
            .as_ref()
            .map(|r| r.collect_pane_ids())
            .unwrap_or_default()
    }

    /// 获取Pane数量
    pub fn pane_count(&self) -> usize {
        self.panes.len()
    }

    /// 树是否为空
    pub fn is_empty(&self) -> bool {
        self.root.is_none()
    }

    /// 获取树根节点引用
    pub fn root(&self) -> Option<&PaneNode> {
        self.root.as_ref()
    }

    /// 计算并分配布局
    pub fn calculate_layout(&mut self, viewport: Rect) {
        if let Some(root) = self.root.take() {
            self.assign_layout(&root, viewport);
            self.root = Some(root);
        }
    }

    /// 递归分配布局
    fn assign_layout(&mut self, node: &PaneNode, rect: Rect) {
        match node {
            PaneNode::Leaf(id) => {
                if let Some(pane) = self.panes.get_mut(id) {
                    pane.set_rect(rect);
                }
            }
            PaneNode::Split { direction, ratio, first, second } => {
                let (first_rect, second_rect) = match direction {
                    SplitDirection::Horizontal => rect.split_horizontal(*ratio),
                    SplitDirection::Vertical => rect.split_vertical(*ratio),
                };
                self.assign_layout(first, first_rect);
                self.assign_layout(second, second_rect);
            }
        }
    }

    /// 根据位置查找Pane
    pub fn find_pane_at(&self, x: f32, y: f32) -> Option<PaneId> {
        for (id, pane) in &self.panes {
            if pane.rect().contains(x, y) {
                return Some(*id);
            }
        }
        None
    }

    /// 导航到相邻Pane（旧API，保留兼容）
    pub fn navigate(&mut self, direction: SplitDirection) -> Option<PaneId> {
        match direction {
            SplitDirection::Horizontal => self.navigate_direction(NavigationDirection::Right),
            SplitDirection::Vertical => self.navigate_direction(NavigationDirection::Down),
        }
    }

    /// 4方向导航到相邻Pane
    pub fn navigate_direction(&mut self, direction: NavigationDirection) -> Option<PaneId> {
        let current_id = self.focused_pane?;
        let current_rect = *self.panes.get(&current_id)?.rect();
        let (cx, cy) = current_rect.center();

        // 根据方向过滤候选Pane
        let target = self.panes.iter()
            .filter(|(id, _)| **id != current_id)
            .filter(|(_, pane)| {
                let rect = pane.rect();
                let (px, py) = rect.center();
                match direction {
                    NavigationDirection::Left => px < cx,
                    NavigationDirection::Right => px > cx,
                    NavigationDirection::Up => py < cy,
                    NavigationDirection::Down => py > cy,
                }
            })
            .min_by(|(_, a), (_, b)| {
                let (ax, ay) = a.rect().center();
                let (bx, by) = b.rect().center();

                // 计算与当前Pane中心的距离，优先考虑主方向
                let dist_a = match direction {
                    NavigationDirection::Left | NavigationDirection::Right => {
                        (ax - cx).abs() + (ay - cy).abs() * 0.5
                    }
                    NavigationDirection::Up | NavigationDirection::Down => {
                        (ax - cx).abs() * 0.5 + (ay - cy).abs()
                    }
                };
                let dist_b = match direction {
                    NavigationDirection::Left | NavigationDirection::Right => {
                        (bx - cx).abs() + (by - cy).abs() * 0.5
                    }
                    NavigationDirection::Up | NavigationDirection::Down => {
                        (bx - cx).abs() * 0.5 + (by - cy).abs()
                    }
                };
                dist_a.partial_cmp(&dist_b).unwrap()
            })
            .map(|(id, _)| *id);

        if let Some(id) = target {
            let _ = self.set_focus(id);
        }

        target
    }

    /// 循环切换到下一个Pane
    pub fn focus_next(&mut self) -> Option<PaneId> {
        let ids = self.pane_ids();
        if ids.is_empty() {
            return None;
        }

        let current_idx = self.focused_pane
            .and_then(|id| ids.iter().position(|&i| i == id))
            .unwrap_or(0);

        let next_idx = (current_idx + 1) % ids.len();
        let next_id = ids[next_idx];
        let _ = self.set_focus(next_id);
        Some(next_id)
    }

    /// 循环切换到上一个Pane
    pub fn focus_prev(&mut self) -> Option<PaneId> {
        let ids = self.pane_ids();
        if ids.is_empty() {
            return None;
        }

        let current_idx = self.focused_pane
            .and_then(|id| ids.iter().position(|&i| i == id))
            .unwrap_or(0);

        let prev_idx = if current_idx == 0 { ids.len() - 1 } else { current_idx - 1 };
        let prev_id = ids[prev_idx];
        let _ = self.set_focus(prev_id);
        Some(prev_id)
    }

    /// 调整当前焦点Pane的分割比例
    pub fn resize_focused(&mut self, resize_dir: ResizeDirection) -> bool {
        if let Some(pane_id) = self.focused_pane {
            self.resize_pane(pane_id, resize_dir)
        } else {
            false
        }
    }

    /// 调整指定Pane的分割比例
    pub fn resize_pane(&mut self, pane_id: PaneId, resize_dir: ResizeDirection) -> bool {
        if let Some(root) = self.root.take() {
            let (new_root, changed) = self.resize_in_node(root, pane_id, resize_dir);
            self.root = Some(new_root);
            changed
        } else {
            false
        }
    }

    /// 递归查找并调整分割比例
    fn resize_in_node(
        &self,
        node: PaneNode,
        target_id: PaneId,
        resize_dir: ResizeDirection,
    ) -> (PaneNode, bool) {
        match node {
            PaneNode::Leaf(id) => (PaneNode::Leaf(id), false),
            PaneNode::Split { direction, ratio, first, second } => {
                // 检查第一个子节点是否包含目标
                let first_contains = first.collect_pane_ids().contains(&target_id);
                // 检查第二个子节点是否包含目标
                let second_contains = second.collect_pane_ids().contains(&target_id);

                if first_contains || second_contains {
                    // 如果目标在第一个子节点，增大ratio；在第二个子节点，减小ratio
                    let delta = match resize_dir {
                        ResizeDirection::Grow => RESIZE_STEP,
                        ResizeDirection::Shrink => -RESIZE_STEP,
                    };

                    let adjustment = if first_contains { delta } else { -delta };
                    let new_ratio = (ratio + adjustment).clamp(MIN_SPLIT_RATIO, MAX_SPLIT_RATIO);

                    // 递归处理子节点
                    let (new_first, _) = self.resize_in_node(*first, target_id, resize_dir);
                    let (new_second, _) = self.resize_in_node(*second, target_id, resize_dir);

                    let changed = (new_ratio - ratio).abs() > 0.001;
                    (
                        PaneNode::Split {
                            direction,
                            ratio: new_ratio,
                            first: Box::new(new_first),
                            second: Box::new(new_second),
                        },
                        changed,
                    )
                } else {
                    (
                        PaneNode::Split {
                            direction,
                            ratio,
                            first,
                            second,
                        },
                        false,
                    )
                }
            }
        }
    }

    /// 交换两个Pane的位置
    pub fn swap_panes(&mut self, id1: PaneId, id2: PaneId) -> AppResult<()> {
        if !self.panes.contains_key(&id1) || !self.panes.contains_key(&id2) {
            return Err(AppError::Other("One or both panes not found".to_string().into()));
        }

        if let Some(root) = self.root.take() {
            self.root = Some(self.swap_in_node(root, id1, id2));
        }

        Ok(())
    }

    /// 递归交换节点
    fn swap_in_node(&self, node: PaneNode, id1: PaneId, id2: PaneId) -> PaneNode {
        match node {
            PaneNode::Leaf(id) => {
                if id == id1 {
                    PaneNode::Leaf(id2)
                } else if id == id2 {
                    PaneNode::Leaf(id1)
                } else {
                    PaneNode::Leaf(id)
                }
            }
            PaneNode::Split { direction, ratio, first, second } => {
                PaneNode::Split {
                    direction,
                    ratio,
                    first: Box::new(self.swap_in_node(*first, id1, id2)),
                    second: Box::new(self.swap_in_node(*second, id1, id2)),
                }
            }
        }
    }

    /// 获取所有Pane及其布局信息
    pub fn get_all_panes_with_layout(&self) -> Vec<(PaneId, Rect)> {
        self.panes.iter()
            .map(|(id, pane)| (*id, *pane.rect()))
            .collect()
    }
}

impl Default for PaneTree {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_first_pane() {
        let mut tree = PaneTree::new();
        let id = tree.create_first_pane_without_pty().unwrap();

        assert_eq!(tree.pane_count(), 1);
        assert_eq!(tree.focused_pane_id(), Some(id));
    }

    #[test]
    fn test_split_pane() {
        let mut tree = PaneTree::new();
        let first_id = tree.create_first_pane_without_pty().unwrap();
        let second_id = tree.split_pane_with_ratio(
            first_id,
            SplitDirection::Horizontal,
            0.5
        ).unwrap();

        assert_eq!(tree.pane_count(), 2);
        assert!(tree.get_pane(first_id).is_some());
        assert!(tree.get_pane(second_id).is_some());
    }

    #[test]
    fn test_layout_calculation() {
        let mut tree = PaneTree::new();
        let first_id = tree.create_first_pane_without_pty().unwrap();
        tree.split_pane_with_ratio(first_id, SplitDirection::Horizontal, 0.5).unwrap();

        let viewport = Rect::from_size(800.0, 600.0);
        tree.calculate_layout(viewport);

        let first_pane = tree.get_pane(first_id).unwrap();
        assert_eq!(first_pane.rect().width, 400.0);
    }

    #[test]
    fn test_close_pane() {
        let mut tree = PaneTree::new();
        let first_id = tree.create_first_pane_without_pty().unwrap();
        let second_id = tree.split_pane_with_ratio(
            first_id,
            SplitDirection::Horizontal,
            0.5
        ).unwrap();

        tree.close_pane(first_id).unwrap();

        assert_eq!(tree.pane_count(), 1);
        assert!(tree.get_pane(first_id).is_none());
        assert!(tree.get_pane(second_id).is_some());
    }

    #[test]
    fn test_cannot_close_last_pane() {
        let mut tree = PaneTree::new();
        let id = tree.create_first_pane_without_pty().unwrap();

        let result = tree.close_pane(id);
        assert!(result.is_err());
    }
}