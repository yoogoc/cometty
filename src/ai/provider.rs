//! AI提供者trait
//! 定义AI服务的统一接口

use async_trait::async_trait;
use crate::error::AppResult;

/// AI请求类型
#[derive(Clone, Debug)]
pub enum AiRequestType {
    /// 命令补全建议
    CommandSuggestion,
    /// 自然语言转命令
    NaturalLanguageToCommand,
    /// 解释命令
    ExplainCommand,
    /// 错误诊断
    DiagnoseError,
    /// 通用聊天
    Chat,
}

/// AI请求
#[derive(Clone, Debug)]
pub struct AiRequest {
    /// 请求类型
    pub request_type: AiRequestType,
    /// 提示文本
    pub prompt: String,
    /// 上下文信息
    pub context: Option<String>,
    /// 最大token数
    pub max_tokens: Option<u32>,
    /// 温度参数
    pub temperature: Option<f32>,
}

impl AiRequest {
    pub fn new(request_type: AiRequestType, prompt: &str) -> Self {
        Self {
            request_type,
            prompt: prompt.to_string(),
            context: None,
            max_tokens: None,
            temperature: None,
        }
    }

    pub fn with_context(mut self, context: &str) -> Self {
        self.context = Some(context.to_string());
        self
    }

    pub fn with_max_tokens(mut self, max_tokens: u32) -> Self {
        self.max_tokens = Some(max_tokens);
        self
    }

    pub fn with_temperature(mut self, temperature: f32) -> Self {
        self.temperature = Some(temperature);
        self
    }
}

/// AI响应
#[derive(Clone, Debug)]
pub struct AiResponse {
    /// 响应文本
    pub text: String,
    /// 使用的token数
    pub tokens_used: Option<u32>,
    /// 是否来自缓存
    pub from_cache: bool,
    /// 模型名称
    pub model: Option<String>,
}

impl AiResponse {
    pub fn new(text: String) -> Self {
        Self {
            text,
            tokens_used: None,
            from_cache: false,
            model: None,
        }
    }

    pub fn cached(text: String) -> Self {
        Self {
            text,
            tokens_used: None,
            from_cache: true,
            model: None,
        }
    }
}

/// AI提供者trait
#[async_trait]
pub trait AiProvider: Send + Sync {
    /// 发送AI请求
    async fn complete(&self, request: &AiRequest) -> AppResult<AiResponse>;

    /// 简单的文本补全
    async fn complete_text(&self, prompt: &str) -> AppResult<String> {
        let request = AiRequest::new(AiRequestType::Chat, prompt);
        let response = self.complete(&request).await?;
        Ok(response.text)
    }

    /// 获取提供者名称
    fn name(&self) -> &'static str;

    /// 是否可用
    fn is_available(&self) -> bool {
        true
    }

    /// 获取支持的模型列表
    fn supported_models(&self) -> Vec<&'static str> {
        Vec::new()
    }
}

/// AI服务管理器
pub struct AiManager {
    providers: Vec<Box<dyn AiProvider>>,
    default_provider: usize,
    enabled: bool,
}

impl AiManager {
    pub fn new() -> Self {
        Self {
            providers: Vec::new(),
            default_provider: 0,
            enabled: false,
        }
    }

    /// 注册提供者
    pub fn register(&mut self, provider: Box<dyn AiProvider>) {
        tracing::info!("Registering AI provider: {}", provider.name());
        self.providers.push(provider);
    }

    /// 设置默认提供者
    pub fn set_default(&mut self, index: usize) {
        if index < self.providers.len() {
            self.default_provider = index;
        }
    }

    /// 设置默认提供者（按名称）
    pub fn set_default_by_name(&mut self, name: &str) {
        if let Some(index) = self.providers.iter().position(|p| p.name() == name) {
            self.default_provider = index;
        }
    }

    /// 启用/禁用AI功能
    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    /// 是否启用
    pub fn is_enabled(&self) -> bool {
        self.enabled && !self.providers.is_empty()
    }

    /// 获取默认提供者
    pub fn default_provider(&self) -> Option<&dyn AiProvider> {
        self.providers.get(self.default_provider).map(|p| p.as_ref())
    }

    /// 发送请求到默认提供者
    pub async fn complete(&self, request: &AiRequest) -> AppResult<AiResponse> {
        if !self.enabled {
            return Err(crate::error::AppError::ai("AI is disabled".to_string()));
        }

        let provider = self.providers.get(self.default_provider)
            .ok_or_else(|| crate::error::AppError::ai("No AI provider available".to_string()))?;

        provider.complete(request).await
    }

    /// 获取命令建议
    pub async fn get_command_suggestion(&self, input: &str, context: &str) -> AppResult<Vec<String>> {
        let request = AiRequest::new(AiRequestType::CommandSuggestion, input)
            .with_context(context)
            .with_max_tokens(100)
            .with_temperature(0.3);

        let response = self.complete(&request).await?;

        // 解析响应为命令列表
        let suggestions: Vec<String> = response.text
            .lines()
            .map(|l| l.trim().to_string())
            .filter(|l| !l.is_empty())
            .collect();

        Ok(suggestions)
    }

    /// 获取提供者列表
    pub fn list_providers(&self) -> Vec<&str> {
        self.providers.iter().map(|p| p.name()).collect()
    }
}

impl Default for AiManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct MockProvider;

    #[async_trait]
    impl AiProvider for MockProvider {
        async fn complete(&self, _request: &AiRequest) -> AppResult<AiResponse> {
            Ok(AiResponse::new("mock response".to_string()))
        }

        fn name(&self) -> &'static str {
            "mock"
        }
    }

    #[test]
    fn test_ai_request() {
        let request = AiRequest::new(AiRequestType::Chat, "hello")
            .with_context("terminal context")
            .with_max_tokens(100);

        assert_eq!(request.prompt, "hello");
        assert!(request.context.is_some());
        assert_eq!(request.max_tokens, Some(100));
    }

    #[test]
    fn test_ai_manager() {
        let mut manager = AiManager::new();
        assert!(!manager.is_enabled());

        manager.register(Box::new(MockProvider));
        manager.set_enabled(true);

        assert!(manager.is_enabled());
        assert_eq!(manager.list_providers(), vec!["mock"]);
    }
}