use std::sync::Arc;

use sea_orm::DatabaseConnection;

use crate::repository::{AdminUserRepository, UserRepository};
use crate::service::{AdminAuthService, UserService};
use crate::shared::config::Config;

/// 핸들러에 주입되는 공유 상태 (Python: shared/providers.py)
#[derive(Clone)]
pub struct AppState {
    pub user_service: Arc<UserService>,
    pub admin_auth_service: Arc<AdminAuthService>,
}

impl AppState {
    pub fn new(db: DatabaseConnection, config: &Config) -> Self {
        let user_repository = Arc::new(UserRepository::new(db.clone()));
        let admin_user_repository = Arc::new(AdminUserRepository::new(db));
        Self {
            user_service: Arc::new(UserService::new(user_repository, config.secret.clone())),
            admin_auth_service: Arc::new(AdminAuthService::new(
                admin_user_repository,
                config.secret.clone(),
            )),
        }
    }
}
