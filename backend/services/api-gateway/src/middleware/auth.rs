use crate::AppState;
use auth::verify_jwt;
use axum::{
    extract::{Request, State},
    http::StatusCode,
    middleware::Next,
    response::Response,
};
use axum_cookie::CookieManager;

#[derive(Clone)]
pub struct AuthContext {
    pub user_id: String,
    pub role: String,
}

pub async fn auth_middleware(
    cookie: CookieManager,
    State(state): State<AppState>,
    mut req: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    let auth_header = req
        .headers()
        .get("Authorization")
        .and_then(|h| h.to_str().ok())
        .unwrap_or("");

    let cookie_token = cookie.get("access_token").map(|t| t.value().to_string());
    let header_token = auth_header.strip_prefix("Bearer ").map(|t| t.to_string());

    let token = cookie_token
        .or(header_token)
        .ok_or(StatusCode::UNAUTHORIZED)?;

    print!("{}", token);

    let claims = verify_jwt(&token, &state.jwk_cache)
        .await
        .map_err(|_| StatusCode::UNAUTHORIZED)?;

    let ctx = AuthContext {
        user_id: claims.sub,
        role: claims.role,
    };

    req.extensions_mut().insert(ctx);

    Ok(next.run(req).await)
}
