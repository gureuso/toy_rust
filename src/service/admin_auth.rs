use std::sync::Arc;

use sea_orm::DbErr;

use crate::repository::AdminUserRepository;
use crate::schema::admin_user::AdminUserEntity;
use crate::shared::auth::{decode_token, encode_token, Audience};
use crate::shared::error::AppError;
use crate::shared::password::{hash_password, verify_password};

/// 비밀번호 최소 길이
pub const MIN_PASSWORD_LEN: usize = 8;

/// 로그인/가입 실패. `Form` 은 폼 위에 그대로 보여줄 메시지.
#[derive(Debug)]
pub enum AuthError {
    Form(&'static str),
    App(AppError),
}

impl From<DbErr> for AuthError {
    fn from(err: DbErr) -> Self {
        AuthError::App(err.into())
    }
}

/// 관리자 인증 (Python: service/admin_auth.py)
pub struct AdminAuthService {
    admin_user_repository: Arc<AdminUserRepository>,
    secret: String,
}

impl AdminAuthService {
    pub fn new(admin_user_repository: Arc<AdminUserRepository>, secret: String) -> Self {
        Self { admin_user_repository, secret }
    }

    /// 가입 신청. 승인 전 계정이라 토큰은 주지 않는다.
    pub async fn signup(&self, email: &str, password: &str) -> Result<AdminUserEntity, AuthError> {
        let email = email.trim();
        if email.is_empty() || password.is_empty() {
            return Err(AuthError::Form("이메일과 비밀번호를 입력하세요."));
        }
        if password.chars().count() < MIN_PASSWORD_LEN {
            return Err(AuthError::Form("비밀번호는 8자 이상이어야 합니다."));
        }
        if self.admin_user_repository.find_one_by_email(email).await?.is_some() {
            return Err(AuthError::Form("이미 가입한 이메일입니다."));
        }

        let password_hash = hash_password(&self.secret, password);
        Ok(self
            .admin_user_repository
            .create(email.to_owned(), password_hash)
            .await?)
    }

    /// 로그인. 성공하면 관리자용 JWT.
    pub async fn signin(&self, email: &str, password: &str) -> Result<String, AuthError> {
        // 이메일이 없는지 / 비밀번호가 틀렸는지 구분하지 않는다 (가입 여부 노출 방지)
        const INVALID: &str = "이메일 또는 비밀번호가 올바르지 않습니다.";

        let admin = self
            .admin_user_repository
            .find_one_by_email(email.trim())
            .await?
            .ok_or(AuthError::Form(INVALID))?;

        if !verify_password(&self.secret, password, &admin.password) {
            return Err(AuthError::Form(INVALID));
        }
        if !admin.is_active {
            return Err(AuthError::Form("승인되지 않은 계정입니다. 관리자에게 문의하세요."));
        }

        encode_token(&self.secret, admin.id, Audience::Admin).map_err(|err| {
            tracing::error!("jwt encode error: {err}");
            AuthError::App(AppError::Internal)
        })
    }

    /// 쿠키의 토큰으로 관리자 확인. 토큰이 잘못됐거나, 없는 계정이거나, 승인 전이면 None.
    /// (Python: verify_admin_token)
    pub async fn authenticate(&self, token: &str) -> Result<Option<AdminUserEntity>, AppError> {
        let Ok(claims) = decode_token(&self.secret, token, Audience::Admin) else {
            return Ok(None);
        };
        let admin = self.admin_user_repository.find_one_by_id(claims.id).await?;
        Ok(admin.filter(|admin| admin.is_active))
    }
}
