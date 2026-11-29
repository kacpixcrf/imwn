use sqlx::PgPool;
use chrono::{DateTime, Utc};
use serde::Serialize;

#[derive(Serialize, sqlx::FromRow)]
pub struct PlayerRecord {
    pub uuid: String,
    pub name: String,
    pub last_seen: DateTime<Utc>,
    pub last_server_ip: Option<String>,
    pub last_server_port: Option<i32>,
}

pub async fn get_all(pool: &PgPool) -> Result<Vec<PlayerRecord>, sqlx::Error> {
    sqlx::query_as::<_, PlayerRecord>(
        "SELECT uuid, name, last_seen, last_server_ip, last_server_port
         FROM players ORDER BY last_seen DESC"
    )
    .fetch_all(pool)
    .await
}

pub async fn get_by_uuid(pool: &PgPool, uuid: &str) -> Result<Option<PlayerRecord>, sqlx::Error> {
    sqlx::query_as::<_, PlayerRecord>(
        "SELECT uuid, name, last_seen, last_server_ip, last_server_port
         FROM players WHERE uuid = $1"
    )
    .bind(uuid)
    .fetch_optional(pool)
    .await
}

pub async fn upsert(
    pool: &PgPool,
    uuid: &str,
    name: &str,
    last_server_ip: Option<&str>,
    last_server_port: Option<i32>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO players (uuid, name, last_seen, last_server_ip, last_server_port)
         VALUES ($1, $2, $3, $4, $5)
         ON CONFLICT (uuid) DO UPDATE SET
            name = EXCLUDED.name,
            last_seen = EXCLUDED.last_seen,
            last_server_ip = COALESCE(EXCLUDED.last_server_ip, players.last_server_ip),
            last_server_port = COALESCE(EXCLUDED.last_server_port, players.last_server_port)"
    )
    .bind(uuid)
    .bind(name)
    .bind(Utc::now())
    .bind(last_server_ip)
    .bind(last_server_port)
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn clear(pool: &PgPool) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM players").execute(pool).await?;
    Ok(())
}
