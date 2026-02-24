/// 应用GUI初始化和主循环
use crate::error::AppResult;
use crate::app::AppModel;

pub struct GuiApplication {
    #[allow(dead_code)]
    model: AppModel,
}

impl GuiApplication {
    pub fn new(model: AppModel) -> AppResult<Self> {
        tracing::info!("Creating GUI application");
        Ok(Self { model })
    }

    /// 启动应用（主事件循环）
    pub async fn run(&self) -> AppResult<()> {
        tracing::info!("Starting GUI application main loop");

        // TODO: 在第2阶段集成GPUI或cocoa窗口管理
        // 当前实现为占位符

        #[cfg(target_os = "macos")]
        {
            self.run_macos().await?;
        }

        #[cfg(not(target_os = "macos"))]
        {
            tracing::error!("GUI application only supports macOS in Phase 2");
            return Err(crate::error::AppError::Other("Unsupported platform".into()));
        }

        Ok(())
    }

    #[cfg(target_os = "macos")]
    async fn run_macos(&self) -> AppResult<()> {
        tracing::info!("Running macOS GUI application");

        // TODO: 在Phase 2中集成实际的GPUI或cocoa窗口
        // 当前使用占位符演示架构
        tracing::info!("GPUI window would be created here in Phase 2");
        tracing::info!("App is ready for window rendering");

        // 演示：简单的事件循环
        // 实际应用中会有完整的事件处理
        for i in 0..3 {
            tracing::debug!("Event loop iteration: {}", i);
            tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;
        }

        Ok(())
    }
}
