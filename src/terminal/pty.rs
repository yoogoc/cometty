//! PTY/Shell管理模块
//! 使用portable-pty库管理伪终端和Shell进程

use crate::error::{AppError, AppResult};
use portable_pty::PtySize;
use std::io::Write;
use std::sync::Arc;
use parking_lot::Mutex;

/// PTY处理器 - 管理Shell进程和I/O
pub struct PtyHandler {
    /// PTY主端对象（Writer端）
    master_writer: Arc<Mutex<Box<dyn Write + Send>>>,
    /// Shell的PID
    pub pid: u32,
}

impl PtyHandler {
    /// 创建新的PTY处理器并启动Shell
    pub fn new(rows: u16, cols: u16) -> AppResult<Self> {
        tracing::info!("Creating PTY with size: {}x{}", cols, rows);

        // 获取PTY系统
        let pty_system = portable_pty::native_pty_system();

        // 创建PTY大小配置
        let pty_size = PtySize {
            rows,
            cols,
            pixel_width: 0,
            pixel_height: 0,
        };

        // 打开PTY对
        let pair = pty_system
            .openpty(pty_size)
            .map_err(|e| AppError::pty(format!("Failed to open PTY: {}", e)))?;

        // 获取Shell路径
        let shell = crate::utils::shell_helpers::get_shell();
        tracing::debug!("Using shell: {}", shell);

        // 创建命令
        let mut cmd = portable_pty::CommandBuilder::new(&shell);
        cmd.env("TERM", "xterm-256color");

        // 启动Shell进程
        let mut _child = pair
            .slave
            .spawn_command(cmd)
            .map_err(|e| AppError::pty(format!("Failed to spawn shell: {}", e)))?;

        let pid = _child.process_id().unwrap_or(0);
        tracing::info!("Shell process started with PID: {}", pid);

        // 获取主端的写入器
        let master_writer = pair
            .master
            .take_writer()
            .map_err(|e| AppError::pty(format!("Failed to get master writer: {}", e)))?;

        Ok(Self {
            master_writer: Arc::new(Mutex::new(master_writer)),
            pid,
        })
    }

    /// 写入数据到PTY
    pub fn write_input(&self, data: &[u8]) -> AppResult<usize> {
        let mut writer = self.master_writer.lock();
        match writer.write_all(data) {
            Ok(_) => {
                let _ = writer.flush();
                Ok(data.len())
            }
            Err(e) => Err(AppError::pty(format!("Failed to write to PTY: {}", e))),
        }
    }

    /// 读取PTY输出（同步版本）
    pub fn read_output(&self) -> AppResult<Vec<u8>> {
        // TODO: 在第5阶段实现从PTY读取
        Ok(Vec::new())
    }

    /// 异步读取PTY输出（用于事件循环）
    pub async fn read_output_async(&self) -> AppResult<Vec<u8>> {
        // TODO: 在第5阶段实现从PTY读取
        tokio::time::sleep(tokio::time::Duration::from_millis(10)).await;
        Ok(Vec::new())
    }

    /// 调整PTY大小
    pub fn resize(&self, rows: u16, cols: u16) -> AppResult<()> {
        let _pty_size = PtySize {
            rows,
            cols,
            pixel_width: 0,
            pixel_height: 0,
        };

        // TODO: 在第5阶段实现resize逻辑
        tracing::debug!("PTY resize requested to: {}x{}", cols, rows);
        Ok(())
    }

    /// 检查Shell进程是否运行中
    pub fn is_alive(&self) -> bool {
        // TODO: 实现进程检查逻辑
        true
    }
}

/// PTY管理器 - 高级API
pub struct PtyManager {
    handlers: Arc<Mutex<Vec<PtyHandler>>>,
}

impl PtyManager {
    pub fn new() -> Self {
        Self {
            handlers: Arc::new(Mutex::new(Vec::new())),
        }
    }

    /// 创建新的PTY
    pub fn create_pty(&self, rows: u16, cols: u16) -> AppResult<usize> {
        let handler = PtyHandler::new(rows, cols)?;
        let mut handlers = self.handlers.lock();
        handlers.push(handler);
        Ok(handlers.len() - 1)
    }

    /// 获取PTY处理器
    pub fn get_pty(&self, index: usize) -> AppResult<Arc<Mutex<PtyHandler>>> {
        let handlers = self.handlers.lock();
        handlers
            .get(index)
            .map(|h| Arc::new(Mutex::new(h.clone())))
            .ok_or_else(|| AppError::pty("PTY not found".to_string()))
    }

    /// 关闭PTY
    pub fn close_pty(&self, index: usize) -> AppResult<()> {
        let mut handlers = self.handlers.lock();
        if index < handlers.len() {
            handlers.remove(index);
            tracing::info!("PTY {} closed", index);
            Ok(())
        } else {
            Err(AppError::pty("PTY not found".to_string()))
        }
    }
}

impl Default for PtyManager {
    fn default() -> Self {
        Self::new()
    }
}

impl Clone for PtyHandler {
    fn clone(&self) -> Self {
        Self {
            master_writer: Arc::clone(&self.master_writer),
            pid: self.pid,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pty_manager_creation() {
        let manager = PtyManager::new();
        assert_eq!(manager.handlers.lock().len(), 0);
    }
}
