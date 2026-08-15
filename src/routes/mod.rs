pub mod ativos;
pub mod auth;
pub mod dashboard;

use axum::routing::{get, post};
use axum::Router;
use tower_http::services::ServeDir;

use crate::state::AppState;

pub fn criar_router(state: AppState) -> Router {
    Router::new()
        .route("/", get(dashboard::dashboard))
        .route("/login", get(auth::mostrar_login).post(auth::processar_login))
        .route(
            "/register",
            get(auth::mostrar_registro).post(auth::processar_registro),
        )
        .route("/logout", post(auth::logout))
        .route("/ativos", post(ativos::criar))
        .route("/ativos/novo", get(ativos::novo_form))
        .route(
            "/ativos/:id",
            post(ativos::atualizar),
        )
        .route("/ativos/:id/editar", get(ativos::editar_form))
        .route("/ativos/:id/excluir", post(ativos::excluir))
        .nest_service("/static", ServeDir::new("static"))
        .with_state(state)
}
