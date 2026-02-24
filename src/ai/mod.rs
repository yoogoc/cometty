//! AI功能模块
//! 提供AI辅助功能，包括命令建议、错误诊断等

pub mod provider;
pub mod openai;
pub mod cache;
pub mod prompt;

pub use provider::{AiProvider, AiManager, AiRequest, AiResponse, AiRequestType};
pub use openai::{OpenAiProvider, OpenAiConfig, MockProvider};
pub use cache::{AiCache, CacheStats};
pub use prompt::{PromptTemplate, PromptLibrary};