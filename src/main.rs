mod error;
mod models;
mod scanner;

use anyhow::Context;
use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::{get, post},
};
use error::AppError;
use models::{CreateTargetRequest, Target};
use reqwest::{Client, redirect::Policy};
use scanner::scan_target;
use sqlx::{SqlitePool, migrate};
use tracing_subscriber::{EnvFilter, layer::SubscriberExt, util::SubscriberInitExt};
use url::Url;

#[derive(Clone)]
pub struct AppState {
    pub db: SqlitePool,
    pub http_client: Client,
}

static USER_AGENT: &str = concat!(env!["CARGO_PKG_NAME"], "/", env!["CARGO_PKG_VERSION"]);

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

    migrate!().run(&pool).await?;

    let client = reqwest::ClientBuilder::new()
        .connect_timeout(std::time::Duration::from_secs(5))
        .timeout(std::time::Duration::from_secs(8))
        .user_agent(USER_AGENT)
        .redirect(Policy::limited(5))
        .build()?;

    let app = AppState {
        db: pool,
        http_client: client,
    };

    let router = Router::new()
        .route("/targets", get(list_targets).post(create_target))
        .route("/targets/{id}/scan", post(scan_target_handler))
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
    let targets = sqlx::query_as::<_, Target>(
        "SELECT id, url, created_at, last_checked_at FROM targets ORDER BY id DESC",
    )
    .fetch_all(&state.db)
    .await?;
    Ok(Json(targets))
}

async fn create_target(
    State(state): State<AppState>,
    Json(payload): Json<CreateTargetRequest>,
) -> Result<(StatusCode, Json<Target>), AppError> {
    if !payload.url.trim().is_empty() {
        let raw = payload.url.trim();
        let parsed = Url::parse(raw).map_err(|_| AppError::BadRequest("Invalid url".into()))?;
        if !matches!(parsed.scheme(), "http" | "https") {
            return Err(AppError::BadRequest("Only http/https".into()));
        }

        let target =
            sqlx::query_as::<_, Target>("INSERT INTO targets (url) VALUES (?) RETURNING *")
                .bind(parsed.as_str())
                .fetch_one(&state.db)
                .await?;
        Ok((StatusCode::CREATED, Json(target)))
    } else {
        Err(AppError::BadRequest("URL cannot be empty".into()))
    }
}

async fn scan_target_handler(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<StatusCode, AppError> {
    scan_target(&state.db, &state.http_client, id).await?;
    Ok(StatusCode::OK)
}
