use axum::async_trait;
use axum::extract::{FromRef, FromRequestParts};
use axum::http::request::Parts;
use axum_extra::extract::cookie::CookieJar;
use uuid::Uuid;

use crate::auth::jwt::validar_token;
use crate::errors::AppError;
use crate::state::AppState;

pub const COOKIE_NAME: &str = "auth_token";

/// Representa a pessoa usuária autenticada, extraída do cookie JWT.
/// Se o cookie não existir ou o token for inválido/expirado, a requisição
/// é automaticamente redirecionada para a página de login.
#[derive(Debug, Clone)]
pub struct AuthUser {
    pub id: Uuid,
    pub name: String,
    pub email: String,
}

#[async_trait]
impl<S> FromRequestParts<S> for AuthUser
where
    AppState: FromRef<S>,
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let app_state = AppState::from_ref(state);

        let jar = CookieJar::from_headers(&parts.headers);
        let token = jar
            .get(COOKIE_NAME)
            .map(|c| c.value().to_string())
            .ok_or(AppError::Unauthorized)?;

        let claims = validar_token(&token, &app_state.jwt_secret)?;

        Ok(AuthUser {
            id: claims.sub,
            name: claims.name,
            email: claims.email,
        })
    }
}
