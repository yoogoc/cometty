/// 应用GUI初始化和主循环
use crate::error::AppResult;
use crate::app::AppModel;
use crate::terminal::PtyManager;
use crate::utils::constants::{DEFAULT_ROWS, DEFAULT_COLS};
use std::time::Duration;

pub struct GuiApplication {
    #[allow(dead_code)]
    model: AppModel,
    pty_manager: PtyManager,
}

impl GuiApplication {
    pub fn new(model: AppModel) -> AppResult<Self> {
        tracing::info!("Creating GUI application");
        Ok(Self {
            model,
            pty_manager: PtyManager::new(),
        })
    }

    /// 启动应用（主事件循环）
    pub async fn run(&self) -> AppResult<()> {
        tracing::info!("Starting GUI application main loop");

        #[cfg(target_os = "macos")]
        {
            self.run_macos().await?;
        }

        #[cfg(not(target_os = "macos"))]
        {
            tracing::error!("GUI application only supports macOS in Phase 3");
            return Err(crate::error::AppError::Other("Unsupported platform".into()));
        }

        Ok(())
    }

    #[cfg(target_os = "macos")]
    async fn run_macos(&self) -> AppResult<()> {
        tracing::info!("Running macOS GUI application with PTY integration");

        // 第3阶段：创建PTY并启动Shell
        tracing::info!("Phase 3: Initializing PTY and Shell");
        let pty_index = self.pty_manager.create_pty(DEFAULT_ROWS, DEFAULT_COLS)?;
        tracing::info!("PTY created at index: {}", pty_index);

        // 获取PTY处理器
        let pty_handler = self.pty_manager.get_pty(pty_index)?;

        // 演示事件循环：读取Shell输出
        tracing::info!("Starting main event loop...");

        let loop_duration = Duration::from_millis(100);
        let max_iterations = 30; // 约3秒

        for i in 0..max_iterations {
            // 尝试读取PTY输出（在作用域内持有锁，避免跨await点）
            {
                let handler = pty_handler.lock();
                // 使用同步读取而非异步，避免跨await持有锁
                match handler.read_output() {
                    Ok(output) => {
                        if !output.is_empty() {
                            tracing::debug!("Received {} bytes from PTY", output.len());
                            // TODO: 在第4-5阶段处理ANSI序列和缓冲区
                        }
                    }
                    Err(e) => {
                        tracing::warn!("Error reading from PTY: {}", e);
                    }
                }

                // 发送测试命令（可选）
                if i == 5 {
                    let test_cmd = "echo 'PTY Integration Test'\n";
                    tracing::debug!("Sending test command to PTY");
                    match handler.write_input(test_cmd.as_bytes()) {
                        Ok(written) => {
                            tracing::debug!("Wrote {} bytes to PTY", written);
                        }
                        Err(e) => {
                            tracing::warn!("Error writing to PTY: {}", e);
                        }
                    }
                }
            } // handler锁在这里释放

            tokio::time::sleep(loop_duration).await;

            if i % 5 == 0 {
                tracing::debug!("Event loop iteration: {}", i);
            }
        }

        // 清理
        tracing::info!("Shutting down GUI application...");
        self.pty_manager.close_pty(pty_index)?;
        tracing::info!("PTY closed");

        Ok(())
    }
}
