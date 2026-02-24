use thiserror::Error;

/// Cometty应用错误类型
#[derive(Error, Debug)]
pub enum AppError {
    #[error("PTY error: {0}")]
    PtyError(String),

    #[error("Terminal error: {0}")]
    TerminalError(String),

    #[error("Configuration error: {0}")]
    ConfigError(String),

    #[error("JavaScript engine error: {0}")]
    JavaScriptError(String),

    #[error("AI provider error: {0}")]
    AiError(String),

    #[error("Autocomplete error: {0}")]
    AutocompleteError(String),

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),

    #[error("ANSI parse error: {0}")]
    AnsiParseError(String),

    #[error("Serialization error: {0}")]
    SerializationError(#[from] serde_json::Error),

    #[error("Async task error: {0}")]
    AsyncError(String),

    #[error("Other error: {0}")]
    Other(Box<dyn std::error::Error + Send + Sync>),
}

impl From<anyhow::Error> for AppError {
    fn from(err: anyhow::Error) -> Self {
        AppError::Other(err.into())
    }
}

/// Cometty应用结果类型
pub type AppResult<T> = Result<T, AppError>;

impl AppError {
    pub fn pty(msg: impl Into<String>) -> Self {
        AppError::PtyError(msg.into())
    }

    pub fn terminal(msg: impl Into<String>) -> Self {
        AppError::TerminalError(msg.into())
    }

    pub fn config(msg: impl Into<String>) -> Self {
        AppError::ConfigError(msg.into())
    }

    pub fn javascript(msg: impl Into<String>) -> Self {
        AppError::JavaScriptError(msg.into())
    }

    pub fn ai(msg: impl Into<String>) -> Self {
        AppError::AiError(msg.into())
    }

    pub fn ansi_parse(msg: impl Into<String>) -> Self {
        AppError::AnsiParseError(msg.into())
    }
}
