use askama::Template;
use askama_axum::IntoResponse;
use axum::extract::State;

use crate::auth::AuthUser;
use crate::errors::AppError;
use crate::models::{Ativo, ResumoCarteira};
use crate::state::AppState;

#[derive(Template)]
#[template(path = "dashboard.html")]
struct DashboardTemplate {
    user_name: String,
    resumo: ResumoCarteira,
    ativos: Vec<Ativo>,
}

pub async fn dashboard(
    auth: AuthUser,
    State(state): State<AppState>,
) -> Result<impl IntoResponse, AppError> {
    let ativos = sqlx::query_as::<_, Ativo>(
        r#"
        SELECT id, user_id, nome, ticker, tipo, quantidade, preco_medio, preco_atual, criado_em, atualizado_em
        FROM ativos
        WHERE user_id = $1
        ORDER BY criado_em DESC
        "#,
    )
    .bind(auth.id)
    .fetch_all(&state.db)
    .await?;

    let resumo = ResumoCarteira::calcular(&ativos);

    Ok(DashboardTemplate {
        user_name: auth.name,
        resumo,
        ativos,
    })
}
