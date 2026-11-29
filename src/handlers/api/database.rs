use axum::{
    extract::{Query, State},
    http::HeaderMap,
    Json,
};
use serde::Deserialize;
use crate::{db::{chat_repo, player_repo}, error::AppError, state::SharedState};
use super::common::authenticate;

#[derive(Deserialize)]
pub struct LimitQuery {
    pub limit: Option<i64>,
}

pub async fn db_players(
    headers: HeaderMap,
    State(state): State<SharedState>,
    axum::extract::Extension(api_key): axum::extract::Extension<String>,
) -> Result<Json<serde_json::Value>, AppError> {
    authenticate(&headers, &api_key)?;
    let records = player_repo::get_all(&state.db)
        .await
        .map_err(|_| AppError::InternalError)?;
    Ok(Json(serde_json::json!(records)))
}

pub async fn db_chat(
    headers: HeaderMap,
    State(state): State<SharedState>,
    axum::extract::Extension(api_key): axum::extract::Extension<String>,
    Query(params): Query<LimitQuery>,
) -> Result<Json<serde_json::Value>, AppError> {
    authenticate(&headers, &api_key)?;
    let limit = params.limit.unwrap_or(200).min(1000);
    let entries = chat_repo::get_all(&state.db, limit)
        .await
        .map_err(|_| AppError::InternalError)?;
    Ok(Json(serde_json::json!(entries)))
}
