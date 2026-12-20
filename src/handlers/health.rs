use axum::{extract::State, Json};
use serde_json::{json, Value};
use crate::error::AppResult;
use crate::state::AppState;

// [GET] api/v1/health
pub async fn health(State(state): State<AppState>) -> AppResult<Json<Value>>{
    sqlx::query("SELECT 1")// check database connection
        .execute(&state.db)// execute the query, no read result
        .await?;
    Ok(Json(json!({"status": "ok"})))
}