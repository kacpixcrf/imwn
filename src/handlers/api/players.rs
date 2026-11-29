use axum::{
    extract::{Path, Query, State},
    http::HeaderMap,
    Json,
};
use serde::Deserialize;
use crate::{error::AppError, state::SharedState};
use super::common::authenticate;

#[derive(Deserialize)]
pub struct PlayersQuery {
    pub name: Option<String>,
}

pub async fn list_players(
    headers: HeaderMap,
    State(state): State<SharedState>,
    axum::extract::Extension(api_key): axum::extract::Extension<String>,
    Query(params): Query<PlayersQuery>,
) -> Result<Json<serde_json::Value>, AppError> {
    authenticate(&headers, &api_key)?;
    let players = match params.name {
        Some(name) => state.players_by_name(&name),
        None => state.all_players(),
    };
    Ok(Json(serde_json::json!(players)))
}

pub async fn get_player(
    headers: HeaderMap,
    State(state): State<SharedState>,
    axum::extract::Extension(api_key): axum::extract::Extension<String>,
    Path(uuid): Path<String>,
) -> Result<Json<serde_json::Value>, AppError> {
    authenticate(&headers, &api_key)?;
    match state.get_player(&uuid) {
        Some(player) => Ok(Json(serde_json::json!(player))),
        None => Err(AppError::PlayerNotFound),
    }
}
