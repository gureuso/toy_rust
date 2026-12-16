//! 관리자 앱 URL. router 와 shared(인증 추출기)가 같이 쓰므로 shared 에 둔다.

/// 관리자 페이지 URL prefix. 바꿀 때는 여기만 바꾸면 템플릿 링크도 따라간다.
pub const PREFIX: &str = "/zxcv";

/// 로그인 페이지
pub fn signin_url() -> String {
    format!("{PREFIX}/signin")
}
