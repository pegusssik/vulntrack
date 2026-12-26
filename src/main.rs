mod error;
mod models;

use anyhow::Context;
use axum::{Json, Router, extract::State, http::StatusCode, routing::get};
use error::AppError;
use models::{CreateTargetRequest, Target};
use sqlx::{SqlitePool, migrate};
use tracing_subscriber::{EnvFilter, layer::SubscriberExt, util::SubscriberInitExt};

#[derive(Clone)]
pub struct AppState {
    pub db: SqlitePool,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let file_appender = tracing_appender::rolling::daily("logs", "app.log");
    let (non_blocking_file, _guard) = tracing_appender::non_blocking(file_appender);
    let env_filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    let file_layer = tracing_subscriber::fmt::layer()
        .with_writer(non_blocking_file)
        .with_ansi(false);
    let console_layer = tracing_subscriber::fmt::layer();
    tracing_subscriber::registry()
        .with(env_filter)
        .with(file_layer)
        .with(console_layer)
        .init();

    let pool = SqlitePool::connect("sqlite:tracker.db?mode=rwc")
        .await
        .context("Issue with connection to DB")?;

    migrate!("./migrations").run(&pool).await?;

    let app = AppState { db: pool };

    let router = Router::new()
        .route("/targets", get(list_targets).post(create_target))
        .with_state(app);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:9000")
        .await
        .context("Issue with set listener on 127.0.0.1:9000")?;

    axum::serve(listener, router)
        .await
        .context("Error of tracker starting")?;

    Ok(())
}

async fn list_targets(State(state): State<AppState>) -> Result<Json<Vec<Target>>, AppError> {
    let targets = sqlx::query_as::<_, Target>("SELECT * FROM targets ORDER BY id DESC")
        .fetch_all(&state.db)
        .await?;
    Ok(Json(targets))
}

async fn create_target(
    State(state): State<AppState>,
    Json(payload): Json<CreateTargetRequest>,
) -> Result<(StatusCode, Json<Target>), AppError> {
    if !payload.url.trim().is_empty() {
        let target =
            sqlx::query_as::<_, Target>("INSERT INTO targets (url) VALUES (?) RETURNING *")
                .bind(payload.url.trim())
                .fetch_one(&state.db)
                .await?;
        Ok((StatusCode::CREATED, Json(target)))
    } else {
        Err(AppError::BadRequest("URL cannot be empty".into()))
    }
}
