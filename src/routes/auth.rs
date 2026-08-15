use askama::Template;
use askama_axum::IntoResponse;
use axum::extract::State;
use axum::response::Redirect;
use axum::Form;
use axum_extra::extract::cookie::{Cookie, CookieJar};
use time::Duration as CookieDuration;

use crate::auth::jwt::gerar_token;
use crate::auth::password::{hash_password, verify_password};
use crate::auth::COOKIE_NAME;
use crate::errors::AppError;
use crate::models::{LoginForm, RegisterForm, User};
use crate::state::AppState;

#[derive(Template)]
#[template(path = "login.html")]
struct LoginTemplate {
    erro: Option<String>,
}

#[derive(Template)]
#[template(path = "register.html")]
struct RegisterTemplate {
    erro: Option<String>,
}

pub async fn mostrar_login() -> impl IntoResponse {
    LoginTemplate { erro: None }
}

pub async fn mostrar_registro() -> impl IntoResponse {
    RegisterTemplate { erro: None }
}

pub async fn processar_registro(
    State(state): State<AppState>,
    Form(dados): Form<RegisterForm>,
) -> Result<impl IntoResponse, AppError> {
    if dados.name.trim().is_empty() {
        return Ok(RegisterTemplate {
            erro: Some("Informe seu nome.".into()),
        }
        .into_response());
    }

    if dados.password.len() < 6 {
        return Ok(RegisterTemplate {
            erro: Some("A senha deve ter pelo menos 6 caracteres.".into()),
        }
        .into_response());
    }

    if dados.password != dados.password_confirmation {
        return Ok(RegisterTemplate {
            erro: Some("As senhas não coincidem.".into()),
        }
        .into_response());
    }

    let email_normalizado = dados.email.trim().to_lowercase();

    let ja_existe = sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM users WHERE email = $1")
        .bind(&email_normalizado)
        .fetch_one(&state.db)
        .await?;

    if ja_existe > 0 {
        return Ok(RegisterTemplate {
            erro: Some("Já existe uma conta com este e-mail.".into()),
        }
        .into_response());
    }

    let password_hash = hash_password(&dados.password)?;

    let user = sqlx::query_as::<_, User>(
        r#"
        INSERT INTO users (name, email, password_hash)
        VALUES ($1, $2, $3)
        RETURNING id, name, email, password_hash, created_at
        "#,
    )
    .bind(dados.name.trim())
    .bind(&email_normalizado)
    .bind(password_hash)
    .fetch_one(&state.db)
    .await?;

    let jar = criar_cookie_sessao(&user, &state)?;

    Ok((jar, Redirect::to("/")).into_response())
}

pub async fn processar_login(
    State(state): State<AppState>,
    Form(dados): Form<LoginForm>,
) -> Result<impl IntoResponse, AppError> {
    let email_normalizado = dados.email.trim().to_lowercase();

    let user = sqlx::query_as::<_, User>(
        "SELECT id, name, email, password_hash, created_at FROM users WHERE email = $1",
    )
    .bind(&email_normalizado)
    .fetch_optional(&state.db)
    .await?;

    let Some(user) = user else {
        return Ok(LoginTemplate {
            erro: Some("E-mail ou senha inválidos.".into()),
        }
        .into_response());
    };

    if !verify_password(&dados.password, &user.password_hash)? {
        return Ok(LoginTemplate {
            erro: Some("E-mail ou senha inválidos.".into()),
        }
        .into_response());
    }

    let jar = criar_cookie_sessao(&user, &state)?;

    Ok((jar, Redirect::to("/")).into_response())
}

pub async fn logout(jar: CookieJar) -> impl IntoResponse {
    let cookie_removido = Cookie::build((COOKIE_NAME, ""))
        .path("/")
        .max_age(CookieDuration::seconds(0))
        .build();

    (jar.add(cookie_removido), Redirect::to("/login"))
}

/// Gera o token JWT da pessoa usuária e monta o cookie de sessão.
fn criar_cookie_sessao(user: &User, state: &AppState) -> Result<CookieJar, AppError> {
    let token = gerar_token(user.id, &user.name, &user.email, &state.jwt_secret)?;

    let cookie = Cookie::build((COOKIE_NAME, token))
        .path("/")
        .http_only(true)
        .max_age(CookieDuration::hours(24))
        .build();

    Ok(CookieJar::new().add(cookie))
}
