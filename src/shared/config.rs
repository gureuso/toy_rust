use std::env;

/// `.env` 와 환경 변수에서 설정을 읽는다. (Python: Config / JsonConfig)
pub struct Config {
    pub app_mode: String,
    pub app_host: String,
    pub app_port: u16,
    pub database_url: String,
}

impl Config {
    pub const APP_MODE_DEVELOPMENT: &'static str = "dev";

    pub fn from_env() -> Self {
        // .env 파일이 있으면 읽는다. 이미 설정된 환경 변수가 우선한다.
        dotenvy::dotenv().ok();

        Self {
            app_mode: env::var("APP_MODE").unwrap_or_else(|_| Self::APP_MODE_DEVELOPMENT.to_string()),
            app_host: env::var("APP_HOST").unwrap_or_else(|_| "0.0.0.0".to_string()),
            app_port: env::var("APP_PORT")
                .ok()
                .and_then(|p| p.parse().ok())
                .unwrap_or(3000),
            database_url: env::var("DATABASE_URL").expect("DATABASE_URL 이 .env 또는 환경 변수에 없습니다"),
        }
    }

    pub fn is_dev(&self) -> bool {
        self.app_mode == Self::APP_MODE_DEVELOPMENT
    }
}
