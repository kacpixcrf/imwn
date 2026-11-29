use sqlx::PgPool;
use chrono::Utc;
use serde::Serialize;

#[derive(Serialize, sqlx::FromRow)]
pub struct ChatEntry {
    pub id: i64,
    pub player_uuid: String,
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
        "SELECT id, player_uuid, kind, content, sent_at
         FROM chat_history WHERE player_uuid = $1
         ORDER BY sent_at DESC LIMIT $2"
    )
    .bind(player_uuid)
    .bind(limit)
    .fetch_all(pool)
    .await
}
