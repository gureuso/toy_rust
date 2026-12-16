use std::env;

/// `.env` 와 환경 변수에서 설정을 읽는다. (Python: Config / JsonConfig)
pub struct Config {
    pub app_mode: String,
    pub app_host: String,
    /// `api` 앱 포트 (API_PORT, 없으면 예전 이름 APP_PORT)
    pub api_port: u16,
    /// `admin` 앱 포트 (ADMIN_PORT)
    pub admin_port: u16,
    pub database_url: String,
    /// 비밀번호 해시와 JWT 서명에 쓰는 키
    pub secret: String,
    /// API 문서 Basic 인증 아이디 (DOCS_USERNAME). 비밀번호와 둘 다 있어야 문서가 열린다.
    pub docs_username: Option<String>,
    /// API 문서 Basic 인증 비밀번호 (DOCS_PASSWORD)
    pub docs_password: Option<String>,
}

impl Config {
    pub const APP_MODE_DEVELOPMENT: &'static str = "dev";

    pub fn from_env() -> Self {
        // .env 파일이 있으면 읽는다. 이미 설정된 환경 변수가 우선한다.
        dotenvy::dotenv().ok();

        Self {
            app_mode: env::var("APP_MODE").unwrap_or_else(|_| Self::APP_MODE_DEVELOPMENT.to_string()),
            app_host: env::var("APP_HOST").unwrap_or_else(|_| "0.0.0.0".to_string()),
            api_port: port(&["API_PORT", "APP_PORT"], 8000),
            admin_port: port(&["ADMIN_PORT"], 8001),
            database_url: env::var("DATABASE_URL").expect("DATABASE_URL 이 .env 또는 환경 변수에 없습니다"),
            secret: env::var("SECRET").expect("SECRET 이 .env 또는 환경 변수에 없습니다"),
            docs_username: env::var("DOCS_USERNAME").ok(),
            docs_password: env::var("DOCS_PASSWORD").ok(),
        }
    }

    /// dev 가 아니면 쿠키에 Secure 를 붙인다.
    pub fn is_dev(&self) -> bool {
        self.app_mode == Self::APP_MODE_DEVELOPMENT
    }
}

/// 앞의 환경 변수부터 찾아서 포트로 읽는다. 없으면 default.
fn port(keys: &[&str], default: u16) -> u16 {
    keys.iter()
        .find_map(|key| env::var(key).ok()?.parse().ok())
        .unwrap_or(default)
}
