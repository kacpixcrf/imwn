use sqlx::PgPool;
use chrono::Utc;
use serde::Serialize;

#[derive(Serialize, sqlx::FromRow)]
pub struct SessionRecord {
    pub id: i64,
    pub player_uuid: String,
    pub joined_at: chrono::DateTime<Utc>,
    pub left_at: Option<chrono::DateTime<Utc>>,
}

pub async fn start(pool: &PgPool, player_uuid: &str) -> Result<i64, sqlx::Error> {
    let row: (i64,) = sqlx::query_as(
        "INSERT INTO sessions (player_uuid, joined_at) VALUES ($1, $2) RETURNING id"
    )
    .bind(player_uuid)
    .bind(Utc::now())
    .fetch_one(pool)
    .await?;
    Ok(row.0)
}

pub async fn end(pool: &PgPool, session_id: i64) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE sessions SET left_at = $1 WHERE id = $2")
        .bind(Utc::now())
        .bind(session_id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn get_for_player(pool: &PgPool, player_uuid: &str, limit: i64) -> Result<Vec<SessionRecord>, sqlx::Error> {
    sqlx::query_as::<_, SessionRecord>(
        "SELECT id, player_uuid, joined_at, left_at FROM sessions
         WHERE player_uuid = $1
         ORDER BY joined_at DESC LIMIT $2"
    )
    .bind(player_uuid)
    .bind(limit)
    .fetch_all(pool)
    .await
}

pub async fn total_seconds(pool: &PgPool, player_uuid: &str) -> Result<i64, sqlx::Error> {
    let row: (Option<f64>,) = sqlx::query_as(
        "SELECT COALESCE(SUM(EXTRACT(EPOCH FROM (COALESCE(left_at, NOW()) - joined_at))), 0)
         FROM sessions WHERE player_uuid = $1"
    )
    .bind(player_uuid)
    .fetch_one(pool)
    .await?;
    Ok(row.0.unwrap_or(0.0) as i64)
}

pub async fn total_seconds_all(pool: &PgPool) -> Result<Vec<(String, i64)>, sqlx::Error> {
    let rows: Vec<(String, Option<f64>)> = sqlx::query_as(
        "SELECT player_uuid,
                COALESCE(SUM(EXTRACT(EPOCH FROM (COALESCE(left_at, NOW()) - joined_at))), 0)
         FROM sessions GROUP BY player_uuid"
    )
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(|(uuid, secs)| (uuid, secs.unwrap_or(0.0) as i64)).collect())
}
