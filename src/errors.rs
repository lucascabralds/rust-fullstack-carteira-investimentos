use axum::http::StatusCode;
use axum::response::{IntoResponse, Redirect, Response};

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("não autorizado")]
    Unauthorized,

    #[error("não encontrado")]
    NotFound,

    #[error("dados inválidos: {0}")]
    #[allow(dead_code)]
    Validacao(String),

    #[error("erro de banco de dados: {0}")]
    Database(#[from] sqlx::Error),

    #[error("erro interno: {0}")]
    Internal(String),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        match self {
            AppError::Unauthorized => Redirect::to("/login").into_response(),
            AppError::NotFound => (StatusCode::NOT_FOUND, "Recurso não encontrado").into_response(),
            AppError::Validacao(msg) => (StatusCode::BAD_REQUEST, msg).into_response(),
            AppError::Database(err) => {
                tracing::error!(?err, "erro de banco de dados");
                (StatusCode::INTERNAL_SERVER_ERROR, "Erro ao acessar o banco de dados").into_response()
            }
            AppError::Internal(msg) => {
                tracing::error!(%msg, "erro interno");
                (StatusCode::INTERNAL_SERVER_ERROR, "Erro interno do servidor").into_response()
            }
        }
    }
}
