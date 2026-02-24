/// 配置解析器
use crate::error::AppResult;

pub fn parse_config_toml(content: &str) -> AppResult<super::AppConfig> {
    let config: super::AppConfig = toml::from_str(content)
        .map_err(|e| crate::error::AppError::config(format!("Failed to parse TOML config: {}", e)))?;
    Ok(config)
}

pub fn parse_config_json(content: &str) -> AppResult<super::AppConfig> {
    let config: super::AppConfig = serde_json::from_str(content)
        .map_err(|e| crate::error::AppError::config(format!("Failed to parse JSON config: {}", e)))?;
    Ok(config)
}
