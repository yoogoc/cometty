/// 应用全局状态
use parking_lot::RwLock;
use std::sync::Arc;

pub struct AppState {
    // 全局状态数据会在后续阶段添加
}

impl AppState {
    pub fn new() -> Arc<RwLock<Self>> {
        Arc::new(RwLock::new(Self {}))
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new().try_read().unwrap().clone()
    }
}

impl Clone for AppState {
    fn clone(&self) -> Self {
        Self {}
    }
}
