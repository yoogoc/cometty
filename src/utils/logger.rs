use tracing_subscriber::{EnvFilter, fmt, prelude::*};

/// 初始化日志系统
pub fn init_logging(debug: bool) -> crate::error::AppResult<()> {
    let env_filter = if debug {
        EnvFilter::try_from_default_env()
            .or_else(|_| EnvFilter::try_new("debug"))
            .unwrap_or_else(|_| EnvFilter::new("info"))
    } else {
        EnvFilter::try_from_default_env()
            .or_else(|_| EnvFilter::try_new("info"))
            .unwrap_or_else(|_| EnvFilter::new("info"))
    };

    let fmt_layer = fmt::layer()
        .with_writer(std::io::stderr)
        .with_target(true)
        .with_thread_ids(debug)
        .with_line_number(debug)
        .pretty();

    tracing_subscriber::registry()
        .with(env_filter)
        .with(fmt_layer)
        .init();

    if debug {
        tracing::debug!("Debug logging enabled");
    } else {
        tracing::info!("Info logging enabled");
    }

    Ok(())
}

#[macro_export]
macro_rules! debug_assert_ok {
    ($result:expr) => {
        #[cfg(debug_assertions)]
        {
            if let Err(e) = &$result {
                tracing::warn!("Debug assertion failed: {:?}", e);
            }
        }
    };
}
