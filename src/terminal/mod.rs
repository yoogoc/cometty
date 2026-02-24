/// 终端模拟器核心模块
pub mod pty;
pub mod parser;
pub mod buffer;
pub mod cell;
pub mod color;

pub use pty::{PtyHandler, PtyManager};
