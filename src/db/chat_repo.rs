use sqlx::PgPool;
use chrono::Utc;
use serde::Serialize;

#[derive(Serialize, sqlx::FromRow)]
pub struct ChatEntry {
    pub id: i64,
    pub player_uuid: String,
    pub player_name: Option<String>,
    pub kind: String,
    pub content: String,
    pub sent_at: chrono::DateTime<Utc>,
}

pub async fn insert(
    pool: &PgPool,
    player_uuid: &str,
    kind: &str,
    content: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO chat_history (player_uuid, kind, content, sent_at) VALUES ($1, $2, $3, $4)"
    )
    .bind(player_uuid)
    .bind(kind)
    .bind(content)
    .bind(Utc::now())
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn get_for_player(
    pool: &PgPool,
    player_uuid: &str,
    limit: i64,
) -> Result<Vec<ChatEntry>, sqlx::Error> {
    sqlx::query_as::<_, ChatEntry>(
        "SELECT ch.id, ch.player_uuid, p.name AS player_name, ch.kind, ch.content, ch.sent_at
         FROM chat_history ch
         LEFT JOIN players p ON ch.player_uuid = p.uuid
         WHERE ch.player_uuid = $1
         ORDER BY ch.sent_at DESC LIMIT $2"
    )
    .bind(player_uuid)
    .bind(limit)
    .fetch_all(pool)
    .await
}

pub async fn get_all(
    pool: &PgPool,
    limit: i64,
) -> Result<Vec<ChatEntry>, sqlx::Error> {
    sqlx::query_as::<_, ChatEntry>(
        "SELECT ch.id, ch.player_uuid, p.name AS player_name, ch.kind, ch.content, ch.sent_at
         FROM chat_history ch
         LEFT JOIN players p ON ch.player_uuid = p.uuid
         ORDER BY ch.sent_at DESC LIMIT $1"
    )
    .bind(limit)
    .fetch_all(pool)
    .await
}

pub async fn clear(pool: &PgPool) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM chat_history").execute(pool).await?;
    Ok(())
}
