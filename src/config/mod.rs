pub mod js_engine;
pub mod parser;
pub mod loader;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AppConfig {
    pub theme: ThemeConfig,
    pub layout: LayoutConfig,
    pub ai: AiConfig,
    #[serde(default)]
    pub keybindings: std::collections::HashMap<String, String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ThemeConfig {
    pub name: String,
    #[serde(default)]
    pub colors: std::collections::HashMap<String, String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct LayoutConfig {
    pub style: String,
    pub default_split: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AiConfig {
    pub provider: String,
    pub api_key: Option<String>,
    pub model: Option<String>,
    #[serde(default = "default_cache_size")]
    pub cache_size: u32,
}

fn default_cache_size() -> u32 {
    100
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            theme: ThemeConfig {
                name: "dark".to_string(),
                colors: Default::default(),
            },
            layout: LayoutConfig {
                style: "split".to_string(),
                default_split: "horizontal".to_string(),
            },
            ai: AiConfig {
                provider: "openai".to_string(),
                api_key: None,
                model: Some("gpt-4-turbo".to_string()),
                cache_size: 100,
            },
            keybindings: Default::default(),
        }
    }
}
