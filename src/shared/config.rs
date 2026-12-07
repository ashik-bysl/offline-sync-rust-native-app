use crate::shared::errors::AppResult;

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub api_base_url: String,
}

impl AppConfig {
    pub fn from_env() -> Self {
        Self {
            api_base_url: std::env::var("APP_API_BASE_URL")
                .unwrap_or_else(|_| "http://127.0.0.1:8080/api".to_owned()),
        }
    }

    pub fn validate(&self) -> AppResult<()> {
        if !(self.api_base_url.starts_with("http://") || self.api_base_url.starts_with("https://")) {
            return Err("APP_API_BASE_URL must start with http:// or https://".into());
        }
        Ok(())
    }
}
