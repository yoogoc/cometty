/// 主题系统
pub struct Theme {
    pub name: String,
}

impl Theme {
    pub fn default_dark() -> Self {
        Self { name: "dark".to_string() }
    }
}
