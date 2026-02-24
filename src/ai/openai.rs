//! OpenAI API集成
//! 实现与OpenAI API的通信

use async_trait::async_trait;
use crate::error::{AppError, AppResult};
use super::provider::{AiProvider, AiRequest, AiResponse, AiRequestType};

/// OpenAI提供者配置
#[derive(Clone, Debug)]
pub struct OpenAiConfig {
    /// API密钥
    pub api_key: String,
    /// 模型名称
    pub model: String,
    /// API基础URL
    pub base_url: String,
    /// 默认最大token数
    pub default_max_tokens: u32,
    /// 默认温度
    pub default_temperature: f32,
}

impl OpenAiConfig {
    pub fn new(api_key: &str) -> Self {
        Self {
            api_key: api_key.to_string(),
            model: "gpt-4-turbo".to_string(),
            base_url: "https://api.openai.com/v1".to_string(),
            default_max_tokens: 150,
            default_temperature: 0.7,
        }
    }

    pub fn with_model(mut self, model: &str) -> Self {
        self.model = model.to_string();
        self
    }

    pub fn with_base_url(mut self, url: &str) -> Self {
        self.base_url = url.to_string();
        self
    }
}

impl Default for OpenAiConfig {
    fn default() -> Self {
        Self::new("")
    }
}

/// OpenAI提供者
pub struct OpenAiProvider {
    config: OpenAiConfig,
    client: reqwest::Client,
}

impl OpenAiProvider {
    pub fn new(config: OpenAiConfig) -> Self {
        Self {
            config,
            client: reqwest::Client::new(),
        }
    }

    /// 从环境变量创建
    pub fn from_env() -> AppResult<Self> {
        let api_key = std::env::var("OPENAI_API_KEY")
            .map_err(|_| AppError::ai("OPENAI_API_KEY environment variable not set".to_string()))?;

        let model = std::env::var("OPENAI_MODEL")
            .unwrap_or_else(|_| "gpt-4-turbo".to_string());

        let config = OpenAiConfig::new(&api_key).with_model(&model);
        Ok(Self::new(config))
    }

    /// 构建系统提示
    fn get_system_prompt(&self, request_type: &AiRequestType) -> &'static str {
        match request_type {
            AiRequestType::CommandSuggestion => {
                "You are a terminal command assistant. Suggest relevant shell commands based on user input. Be concise."
            }
            AiRequestType::NaturalLanguageToCommand => {
                "You are a command translator. Convert natural language descriptions to shell commands. Output only the command."
            }
            AiRequestType::ExplainCommand => {
                "You are a command explainer. Explain shell commands in simple terms."
            }
            AiRequestType::DiagnoseError => {
                "You are a debugging assistant. Analyze terminal errors and suggest fixes."
            }
            AiRequestType::Chat => {
                "You are a helpful terminal assistant. Keep responses concise and practical."
            }
        }
    }

    /// 发送请求到OpenAI API
    async fn send_request(&self, request: &AiRequest) -> AppResult<AiResponse> {
        let system_prompt = self.get_system_prompt(&request.request_type);
        let max_tokens = request.max_tokens.unwrap_or(self.config.default_max_tokens);
        let temperature = request.temperature.unwrap_or(self.config.default_temperature);

        let mut messages = vec![
            serde_json::json!({
                "role": "system",
                "content": system_prompt
            }),
        ];

        if let Some(ref context) = request.context {
            messages.push(serde_json::json!({
                "role": "user",
                "content": format!("Context: {}", context)
            }));
        }

        messages.push(serde_json::json!({
            "role": "user",
            "content": &request.prompt
        }));

        let body = serde_json::json!({
            "model": &self.config.model,
            "messages": messages,
            "max_tokens": max_tokens,
            "temperature": temperature,
        });

        let url = format!("{}/chat/completions", self.config.base_url);

        let response = self.client
            .post(&url)
            .header("Authorization", format!("Bearer {}", self.config.api_key))
            .header("Content-Type", "application/json")
            .json(&body)
            .send()
            .await
            .map_err(|e| AppError::ai(format!("Failed to send request: {}", e)))?;

        if !response.status().is_success() {
            let status = response.status();
            let error_text = response.text().await.unwrap_or_default();
            return Err(AppError::ai(format!("API error {}: {}", status, error_text)));
        }

        let json: serde_json::Value = response.json().await
            .map_err(|e| AppError::ai(format!("Failed to parse response: {}", e)))?;

        let text = json["choices"][0]["message"]["content"]
            .as_str()
            .unwrap_or("")
            .trim()
            .to_string();

        let tokens_used = json["usage"]["total_tokens"]
            .as_u64()
            .map(|t| t as u32);

        Ok(AiResponse {
            text,
            tokens_used,
            from_cache: false,
            model: Some(self.config.model.clone()),
        })
    }
}

#[async_trait]
impl AiProvider for OpenAiProvider {
    async fn complete(&self, request: &AiRequest) -> AppResult<AiResponse> {
        if self.config.api_key.is_empty() {
            return Err(AppError::ai("API key not configured".to_string()));
        }
        self.send_request(request).await
    }

    fn name(&self) -> &'static str {
        "openai"
    }

    fn is_available(&self) -> bool {
        !self.config.api_key.is_empty()
    }

    fn supported_models(&self) -> Vec<&'static str> {
        vec![
            "gpt-4-turbo",
            "gpt-4",
            "gpt-3.5-turbo",
        ]
    }
}

/// Mock提供者（用于测试和离线模式）
pub struct MockProvider {
    responses: std::collections::HashMap<String, String>,
}

impl MockProvider {
    pub fn new() -> Self {
        Self {
            responses: std::collections::HashMap::new(),
        }
    }

    pub fn add_response(&mut self, prompt_contains: &str, response: &str) {
        self.responses.insert(prompt_contains.to_string(), response.to_string());
    }
}

impl Default for MockProvider {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl AiProvider for MockProvider {
    async fn complete(&self, request: &AiRequest) -> AppResult<AiResponse> {
        // 查找匹配的响应
        for (key, value) in &self.responses {
            if request.prompt.contains(key) {
                return Ok(AiResponse::new(value.clone()));
            }
        }

        // 默认响应
        let response = match request.request_type {
            AiRequestType::CommandSuggestion => "ls\ncd\npwd".to_string(),
            AiRequestType::NaturalLanguageToCommand => "echo 'command'".to_string(),
            AiRequestType::ExplainCommand => "This command performs an operation.".to_string(),
            AiRequestType::DiagnoseError => "Try checking the file permissions.".to_string(),
            AiRequestType::Chat => "I'm a mock AI assistant.".to_string(),
        };

        Ok(AiResponse::new(response))
    }

    fn name(&self) -> &'static str {
        "mock"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_openai_config() {
        let config = OpenAiConfig::new("test-key")
            .with_model("gpt-4")
            .with_base_url("https://custom.api.com");

        assert_eq!(config.api_key, "test-key");
        assert_eq!(config.model, "gpt-4");
        assert_eq!(config.base_url, "https://custom.api.com");
    }

    #[test]
    fn test_openai_provider_availability() {
        let empty_config = OpenAiConfig::new("");
        let provider = OpenAiProvider::new(empty_config);
        assert!(!provider.is_available());

        let valid_config = OpenAiConfig::new("some-key");
        let provider = OpenAiProvider::new(valid_config);
        assert!(provider.is_available());
    }

    #[tokio::test]
    async fn test_mock_provider() {
        let mut mock = MockProvider::new();
        mock.add_response("hello", "Hi there!");

        let request = AiRequest::new(AiRequestType::Chat, "hello world");
        let response = mock.complete(&request).await.unwrap();

        assert_eq!(response.text, "Hi there!");
    }

    #[tokio::test]
    async fn test_mock_provider_default_response() {
        let mock = MockProvider::new();

        let request = AiRequest::new(AiRequestType::CommandSuggestion, "something");
        let response = mock.complete(&request).await.unwrap();

        assert!(response.text.contains("ls"));
    }
}