/// GPUI应用Model
use crate::config::AppConfig;
use uuid::Uuid;

pub struct AppModel {
    pub config: AppConfig,
    pub selected_pane_id: Uuid,
    pub running: bool,
}

impl AppModel {
    pub fn new(config: AppConfig) -> Self {
        Self {
            config,
            selected_pane_id: Uuid::new_v4(),
            running: true,
        }
    }
}
