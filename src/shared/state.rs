use std::sync::Arc;

use sea_orm::DatabaseConnection;

use crate::repository::{AdminUserRepository, UserRepository};
use crate::service::{AdminAuthService, UserService};
use crate::shared::auth::TokenKeys;
use crate::shared::basic_auth::BasicCredentials;
use crate::shared::config::Config;

/// 핸들러에 주입되는 공유 상태 (Python: shared/providers.py)
#[derive(Clone)]
pub struct AppState {
    pub user_service: Arc<UserService>,
    pub admin_auth_service: Arc<AdminAuthService>,
    /// 토큰 쿠키에 Secure 를 붙일지 (dev 가 아니면 true)
    pub secure_cookie: bool,
    /// API 문서 Basic 인증 계정. None 이면 문서를 아예 띄우지 않는다.
    pub docs_credentials: Option<Arc<BasicCredentials>>,
}

impl AppState {
    pub fn new(db: DatabaseConnection, config: &Config) -> Self {
        let token_keys = Arc::new(TokenKeys::new(&config.secret).expect("SECRET 으로 JWT 키를 만들 수 없습니다"));
        let user_repository = Arc::new(UserRepository::new(db.clone()));
        let admin_user_repository = Arc::new(AdminUserRepository::new(db));
        Self {
            user_service: Arc::new(UserService::new(
                user_repository,
                token_keys.clone(),
                config.secret.clone(),
            )),
            admin_auth_service: Arc::new(AdminAuthService::new(
                admin_user_repository,
                token_keys,
                config.secret.clone(),
            )),
            secure_cookie: !config.is_dev(),
            docs_credentials: BasicCredentials::from_parts(
                config.docs_username.clone(),
                config.docs_password.clone(),
            )
            .map(Arc::new),
        }
    }
}
