use sqlx::PgPool;
use chrono::{DateTime, Utc};
use serde::Serialize;
use crate::models::player::DeathLocation;

#[derive(Serialize, sqlx::FromRow)]
pub struct PlayerRecord {
    pub uuid: String,
    pub name: String,
    pub last_seen: DateTime<Utc>,
    pub last_server_ip: Option<String>,
    pub last_server_port: Option<i32>,
    pub last_death_x: Option<f64>,
    pub last_death_y: Option<f64>,
    pub last_death_z: Option<f64>,
    pub last_death_dimension: Option<String>,
}

pub async fn get_all(pool: &PgPool) -> Result<Vec<PlayerRecord>, sqlx::Error> {
    sqlx::query_as::<_, PlayerRecord>(
        "SELECT uuid, name, last_seen, last_server_ip, last_server_port,
         last_death_x, last_death_y, last_death_z, last_death_dimension
         FROM players ORDER BY last_seen DESC"
    )
    .fetch_all(pool)
    .await
}

pub async fn upsert(
    pool: &PgPool,
    uuid: &str,
    name: &str,
    last_server_ip: Option<&str>,
    last_server_port: Option<i32>,
    last_death: Option<&DeathLocation>,
) -> Result<(), sqlx::Error> {
    let (dx, dy, dz, ddim) = match last_death {
        Some(d) => (Some(d.x), Some(d.y), Some(d.z), Some(d.dimension.as_str())),
        None => (None, None, None, None),
    };

    sqlx::query(
        "INSERT INTO players (uuid, name, last_seen, last_server_ip, last_server_port,
            last_death_x, last_death_y, last_death_z, last_death_dimension)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
         ON CONFLICT (uuid) DO UPDATE SET
            name = EXCLUDED.name,
            last_seen = EXCLUDED.last_seen,
            last_server_ip = COALESCE(EXCLUDED.last_server_ip, players.last_server_ip),
            last_server_port = COALESCE(EXCLUDED.last_server_port, players.last_server_port),
            last_death_x = COALESCE(EXCLUDED.last_death_x, players.last_death_x),
            last_death_y = COALESCE(EXCLUDED.last_death_y, players.last_death_y),
            last_death_z = COALESCE(EXCLUDED.last_death_z, players.last_death_z),
            last_death_dimension = COALESCE(EXCLUDED.last_death_dimension, players.last_death_dimension)"
    )
    .bind(uuid)
    .bind(name)
    .bind(Utc::now())
    .bind(last_server_ip)
    .bind(last_server_port)
    .bind(dx)
    .bind(dy)
    .bind(dz)
    .bind(ddim)
    .execute(pool)
    .await?;

    Ok(())
}
