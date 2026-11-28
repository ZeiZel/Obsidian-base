mod migration;
mod tasks;

use std::{sync::Arc, time::Duration};

use axum::{Router, extract::DefaultBodyLimit, http::StatusCode, routing::get};
use sea_orm::{ConnectOptions, Database, DatabaseConnection, DbErr};
use sea_orm_migration::MigratorTrait;
use tower_http::{timeout::TimeoutLayer, trace::TraceLayer};

use tasks::{TaskService, postgres::PostgresTaskRepository, routes};

pub async fn connect(dsn: &str) -> Result<DatabaseConnection, DbErr> {
    let mut options = ConnectOptions::new(dsn);
    options
        .max_connections(5)
        .connect_timeout(Duration::from_secs(5))
        .acquire_timeout(Duration::from_secs(2))
        .sqlx_logging(false);
    Database::connect(options).await
}

pub async fn migrate(db: &DatabaseConnection) -> Result<(), DbErr> {
    migration::Migrator::up(db, None).await
}

pub fn app(db: DatabaseConnection) -> Router {
    let service = TaskService::new(Arc::new(PostgresTaskRepository::new(db)));
    Router::new()
        .route("/health", get(|| async { "ok" }))
        .nest("/tasks", routes().with_state(service))
        .layer(DefaultBodyLimit::max(16 * 1024))
        .layer(TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            Duration::from_secs(5),
        ))
        .layer(TraceLayer::new_for_http())
}
