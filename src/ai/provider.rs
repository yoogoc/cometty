/// AI提供者trait
use async_trait::async_trait;
use crate::error::AppResult;

#[async_trait]
pub trait AiProvider: Send + Sync {
    async fn complete(&self, prompt: &str) -> AppResult<String>;
    fn name(&self) -> &'static str;
}
