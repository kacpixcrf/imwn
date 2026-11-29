mod config;
mod constants;
mod db;
mod error;
mod handlers;
mod models;
mod server;
mod state;
mod ws;

use std::net::SocketAddr;
use tokio::net::TcpListener;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() {
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::try_from_default_env()
            .unwrap_or_else(|_| "imwn=info".into()))
        .with(tracing_subscriber::fmt::layer())
        .init();

    let config = config::Config::from_env().unwrap_or_else(|err| {
        tracing::error!("{}", err);
        std::process::exit(1);
    });

    let db = sqlx::PgPool::connect(&config.database_url).await.unwrap_or_else(|err| {
        tracing::error!("failed to connect to database: {}", err);
        std::process::exit(1);
    });

    db::init(&db).await.unwrap_or_else(|err| {
        tracing::error!("failed to initialize database: {}", err);
        std::process::exit(1);
    });

    let addr = SocketAddr::from(([0, 0, 0, 0], config.port));
    let (router, _) = server::build(&config, db);

    let listener = TcpListener::bind(addr).await.unwrap_or_else(|err| {
        tracing::error!("failed to bind to {}: {}", addr, err);
        std::process::exit(1);
    });

    tracing::info!("listening on {}", addr);

    axum::serve(listener, router).await.unwrap_or_else(|err| {
        tracing::error!("server error: {}", err);
        std::process::exit(1);
    });
}
