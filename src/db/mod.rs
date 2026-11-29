pub mod player_repo;
pub mod chat_repo;
pub mod session_repo;

use sqlx::PgPool;

pub async fn init(pool: &PgPool) -> Result<(), sqlx::Error> {
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS players (
            uuid TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            last_seen TIMESTAMPTZ NOT NULL,
            last_server_ip TEXT,
            last_server_port INTEGER,
            last_death_x DOUBLE PRECISION,
            last_death_y DOUBLE PRECISION,
            last_death_z DOUBLE PRECISION,
            last_death_dimension TEXT
        )"
    )
    .execute(pool)
    .await?;

    sqlx::query(
        "CREATE TABLE IF NOT EXISTS chat_history (
            id BIGSERIAL PRIMARY KEY,
            player_uuid TEXT NOT NULL REFERENCES players(uuid) ON DELETE CASCADE,
            kind TEXT NOT NULL,
            content TEXT NOT NULL,
            sent_at TIMESTAMPTZ NOT NULL
        )"
    )
    .execute(pool)
    .await?;

    sqlx::query(
        "CREATE TABLE IF NOT EXISTS sessions (
            id BIGSERIAL PRIMARY KEY,
            player_uuid TEXT NOT NULL REFERENCES players(uuid) ON DELETE CASCADE,
            joined_at TIMESTAMPTZ NOT NULL,
            left_at TIMESTAMPTZ
        )"
    )
    .execute(pool)
    .await?;

    Ok(())
}
