use askama::Template;
use askama_axum::IntoResponse;
use axum::extract::{Path, State};
use axum::response::Redirect;
use axum::Form;
use uuid::Uuid;

use crate::auth::AuthUser;
use crate::errors::AppError;
use crate::models::{Ativo, AtivoForm};
use crate::state::AppState;

#[derive(Template)]
#[template(path = "ativo_form.html")]
struct AtivoFormTemplate {
    user_name: String,
    titulo: String,
    action: String,
    erro: Option<String>,
    ativo: Option<Ativo>,
    tipo_atual: String,
}

const TIPOS_VALIDOS: [&str; 6] = ["Ação", "FII", "Renda Fixa", "Cripto", "Tesouro Direto", "Outro"];

fn validar_ativo(dados: &AtivoForm) -> Result<(), String> {
    if dados.nome.trim().is_empty() {
        return Err("Informe o nome do ativo.".into());
    }
    if dados.ticker.trim().is_empty() {
        return Err("Informe o ticker / código do ativo.".into());
    }
    if !TIPOS_VALIDOS.contains(&dados.tipo.as_str()) {
        return Err("Selecione um tipo de ativo válido.".into());
    }
    if dados.quantidade <= 0.0 {
        return Err("A quantidade deve ser maior que zero.".into());
    }
    if dados.preco_medio < 0.0 || dados.preco_atual < 0.0 {
        return Err("Os preços não podem ser negativos.".into());
    }
    Ok(())
}

pub async fn novo_form(auth: AuthUser) -> impl IntoResponse {
    AtivoFormTemplate {
        user_name: auth.name,
        titulo: "Novo ativo".into(),
        action: "/ativos".into(),
        erro: None,
        ativo: None,
        tipo_atual: "Ação".into(),
    }
}

pub async fn criar(
    auth: AuthUser,
    State(state): State<AppState>,
    Form(dados): Form<AtivoForm>,
) -> Result<impl IntoResponse, AppError> {
    if let Err(erro) = validar_ativo(&dados) {
        return Ok(AtivoFormTemplate {
            user_name: auth.name,
            titulo: "Novo ativo".into(),
            action: "/ativos".into(),
            erro: Some(erro),
            tipo_atual: dados.tipo.clone(),
            ativo: None,
        }
        .into_response());
    }

    sqlx::query(
        r#"
        INSERT INTO ativos (user_id, nome, ticker, tipo, quantidade, preco_medio, preco_atual)
        VALUES ($1, $2, $3, $4, $5, $6, $7)
        "#,
    )
    .bind(auth.id)
    .bind(dados.nome.trim())
    .bind(dados.ticker.trim().to_uppercase())
    .bind(&dados.tipo)
    .bind(dados.quantidade)
    .bind(dados.preco_medio)
    .bind(dados.preco_atual)
    .execute(&state.db)
    .await?;

    Ok(Redirect::to("/").into_response())
}

async fn buscar_ativo_do_usuario(
    state: &AppState,
    user_id: Uuid,
    ativo_id: Uuid,
) -> Result<Ativo, AppError> {
    sqlx::query_as::<_, Ativo>(
        r#"
        SELECT id, user_id, nome, ticker, tipo, quantidade, preco_medio, preco_atual, criado_em, atualizado_em
        FROM ativos
        WHERE id = $1 AND user_id = $2
        "#,
    )
    .bind(ativo_id)
    .bind(user_id)
    .fetch_optional(&state.db)
    .await?
    .ok_or(AppError::NotFound)
}

pub async fn editar_form(
    auth: AuthUser,
    State(state): State<AppState>,
    Path(ativo_id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    let ativo = buscar_ativo_do_usuario(&state, auth.id, ativo_id).await?;

    Ok(AtivoFormTemplate {
        user_name: auth.name,
        titulo: "Editar ativo".into(),
        action: format!("/ativos/{}", ativo.id),
        erro: None,
        tipo_atual: ativo.tipo.clone(),
        ativo: Some(ativo),
    })
}

pub async fn atualizar(
    auth: AuthUser,
    State(state): State<AppState>,
    Path(ativo_id): Path<Uuid>,
    Form(dados): Form<AtivoForm>,
) -> Result<impl IntoResponse, AppError> {
    // garante que o ativo existe e pertence à pessoa usuária autenticada
    let ativo_atual = buscar_ativo_do_usuario(&state, auth.id, ativo_id).await?;

    if let Err(erro) = validar_ativo(&dados) {
        return Ok(AtivoFormTemplate {
            user_name: auth.name,
            titulo: "Editar ativo".into(),
            action: format!("/ativos/{}", ativo_id),
            erro: Some(erro),
            tipo_atual: dados.tipo.clone(),
            ativo: Some(ativo_atual),
        }
        .into_response());
    }

    sqlx::query(
        r#"
        UPDATE ativos
        SET nome = $1, ticker = $2, tipo = $3, quantidade = $4,
            preco_medio = $5, preco_atual = $6, atualizado_em = now()
        WHERE id = $7 AND user_id = $8
        "#,
    )
    .bind(dados.nome.trim())
    .bind(dados.ticker.trim().to_uppercase())
    .bind(&dados.tipo)
    .bind(dados.quantidade)
    .bind(dados.preco_medio)
    .bind(dados.preco_atual)
    .bind(ativo_id)
    .bind(auth.id)
    .execute(&state.db)
    .await?;

    Ok(Redirect::to("/").into_response())
}

pub async fn excluir(
    auth: AuthUser,
    State(state): State<AppState>,
    Path(ativo_id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    sqlx::query("DELETE FROM ativos WHERE id = $1 AND user_id = $2")
        .bind(ativo_id)
        .bind(auth.id)
        .execute(&state.db)
        .await?;

    Ok(Redirect::to("/"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dados_validos() -> AtivoForm {
        AtivoForm {
            nome: "Tesouro Selic 2029".into(),
            ticker: "SELIC2029".into(),
            tipo: "Tesouro Direto".into(),
            quantidade: 10.0,
            preco_medio: 100.0,
            preco_atual: 105.0,
        }
    }

    #[test]
    fn aceita_ativo_valido() {
        assert!(validar_ativo(&dados_validos()).is_ok());
    }

    #[test]
    fn rejeita_nome_vazio() {
        let mut dados = dados_validos();
        dados.nome = "   ".into();
        assert!(validar_ativo(&dados).is_err());
    }

    #[test]
    fn rejeita_ticker_vazio() {
        let mut dados = dados_validos();
        dados.ticker = "".into();
        assert!(validar_ativo(&dados).is_err());
    }

    #[test]
    fn rejeita_tipo_invalido() {
        let mut dados = dados_validos();
        dados.tipo = "Bitcoin do Vizinho".into();
        assert!(validar_ativo(&dados).is_err());
    }

    #[test]
    fn rejeita_quantidade_zero_ou_negativa() {
        let mut dados = dados_validos();
        dados.quantidade = 0.0;
        assert!(validar_ativo(&dados).is_err());

        dados.quantidade = -5.0;
        assert!(validar_ativo(&dados).is_err());
    }

    #[test]
    fn rejeita_precos_negativos() {
        let mut dados = dados_validos();
        dados.preco_medio = -1.0;
        assert!(validar_ativo(&dados).is_err());

        let mut dados2 = dados_validos();
        dados2.preco_atual = -1.0;
        assert!(validar_ativo(&dados2).is_err());
    }
}
