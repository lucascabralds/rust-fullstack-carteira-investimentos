mod auth;
mod errors;
mod models;
mod routes;
mod state;

use std::net::SocketAddr;

use sqlx::postgres::PgPoolOptions;
use tracing_subscriber::EnvFilter;

use state::AppState;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();

    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .init();

    let database_url = std::env::var("DATABASE_URL")
        .expect("defina DATABASE_URL no arquivo .env (veja .env.example)");

    let jwt_secret = std::env::var("JWT_SECRET")
        .expect("defina JWT_SECRET no arquivo .env (veja .env.example)");

    let porta: u16 = std::env::var("PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(3000);

    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(&database_url)
        .await
        .expect("não foi possível conectar ao banco de dados");

    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("falha ao rodar as migrations");

    let state = AppState {
        db: pool,
        jwt_secret,
    };

    let app = routes::criar_router(state);

    let endereco = SocketAddr::from(([0, 0, 0, 0], porta));
    tracing::info!("servidor rodando em http://{endereco}");

    let listener = tokio::net::TcpListener::bind(endereco).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
