/// 配置加载器
use std::path::{PathBuf, Path};
use crate::error::AppResult;

pub struct ConfigLoader;

impl ConfigLoader {
    /// 按优先级加载配置文件
    /// 1. CLI指定的路径
    /// 2. 环境变量 COMETTY_CONFIG
    /// 3. ~/.config/cometty/*.js
    /// 4. ./config.js
    /// 5. 内置默认配置
    pub fn load(cli_config_path: Option<PathBuf>) -> AppResult<super::AppConfig> {
        // 1. CLI参数
        if let Some(path) = cli_config_path {
            if path.exists() {
                tracing::info!("Loading config from CLI path: {:?}", path);
                return Self::load_from_file(&path);
            }
        }

        // 2. 环境变量
        if let Ok(env_path) = std::env::var("COMETTY_CONFIG") {
            let path = PathBuf::from(&env_path);
            if path.exists() {
                tracing::info!("Loading config from env COMETTY_CONFIG: {:?}", path);
                return Self::load_from_file(&path);
            }
        }

        // 3. ~/.config/cometty/config.js
        let config_dir = crate::utils::shell_helpers::get_config_dir();
        let config_file = config_dir.join("config.js");
        if config_file.exists() {
            tracing::info!("Loading config from: {:?}", config_file);
            return Self::load_from_file(&config_file);
        }

        // 4. ./config.js
        let local_config = PathBuf::from("config.js");
        if local_config.exists() {
            tracing::info!("Loading config from local: {:?}", local_config);
            return Self::load_from_file(&local_config);
        }

        // 5. 默认配置
        tracing::info!("Using default configuration");
        Ok(super::AppConfig::default())
    }

    fn load_from_file(path: &Path) -> AppResult<super::AppConfig> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| crate::error::AppError::config(format!("Failed to read config file: {}", e)))?;

        // 如果是 .js 文件，使用 Boa 引擎解析
        if path.extension().and_then(|s| s.to_str()) == Some("js") {
            let mut engine = crate::config::js_engine::BoaEngine::new(path.to_path_buf())?;
            engine.load_config()
        } else if path.extension().and_then(|s| s.to_str()) == Some("toml") {
            super::parser::parse_config_toml(&content)
        } else if path.extension().and_then(|s| s.to_str()) == Some("json") {
            super::parser::parse_config_json(&content)
        } else {
            // 尝试推断格式
            if content.trim_start().starts_with('{') || content.trim_start().starts_with('[') {
                super::parser::parse_config_json(&content)
            } else {
                super::parser::parse_config_toml(&content)
            }
        }
    }
}
