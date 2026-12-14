use std::sync::Arc;

use sea_orm::DatabaseConnection;

use crate::repository::UserRepository;
use crate::service::UserService;
use crate::shared::config::Config;

/// 핸들러에 주입되는 공유 상태 (Python: shared/providers.py)
#[derive(Clone)]
pub struct AppState {
    pub user_service: Arc<UserService>,
}

impl AppState {
    pub fn new(db: DatabaseConnection, config: &Config) -> Self {
        let user_repository = Arc::new(UserRepository::new(db));
        Self {
            user_service: Arc::new(UserService::new(user_repository, config.secret.clone())),
        }
    }
}
