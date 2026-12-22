use axum::{Json, extract::{Path, Query, State}, http::StatusCode};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{AssertSqlSafe, prelude::FromRow};

use crate::{
    auth::AuthUser,
    error::{AppError, AppResult, one_of, require},
    handlers::{Pagination, SearchQuery},
    state::AppState,
};

pub const TYPES: &[&str] = &["Call", "Meeting", "Email", "Task"];
pub const STATUS: &[&str] = &["Pending", "Completed"];

#[derive(Serialize, FromRow)]
pub struct Activity {
    pub id: i64,
    pub title: String,
    pub related_to: String,
    pub activity_type: String,
    pub due_at: Option<DateTime<Utc>>,
    pub status: String,
    pub notes: String,
    pub created_by: Option<i64>,
    pub created_by_name: Option<String>,
    pub created_at: DateTime<Utc>,
}

// Base query: activities + name of the user who created it.
// Callers append WHERE / ORDER BY (always use the a. prefix).
pub const SELECT_ACTIVITY: &str = "
    SELECT a.id, a.title, a.related_to, a.activity_type, a.due_at, a.status, a.notes,
           a.created_by, u.name AS created_by_name, a.created_at
    FROM activities a
    LEFT JOIN users u ON u.id = a.created_by
";

#[derive(Deserialize)]
pub struct ActivityInput {
    pub title: String,
    #[serde(default)]
    pub related_to: String,
    pub activity_type: String,
    pub due_at: Option<DateTime<Utc>>,
    pub status: String,
    #[serde(default)]
    pub notes: String,
}

impl ActivityInput {
    fn validate(&self) -> AppResult<()> {
        require(&self.title, "Title")?;
        one_of(self.activity_type.trim(), TYPES, "Type")?;
        one_of(self.status.trim(), STATUS, "Status")
    }
}

// [GET] api/v1/activities?q=&stage=&page=&limit=
// Searches title and related_to; the optional ?stage= filter is applied to status.
pub async fn get_all(
    State(state): State<AppState>,
    _user: AuthUser,
    Query(pages): Query<Pagination>,
    Query(query): Query<SearchQuery>,
) -> AppResult<Json<Vec<Activity>>> {
    let status = query
        .stage
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());

    let activities = sqlx::query_as::<_, Activity>(AssertSqlSafe(format!(
        "
            {SELECT_ACTIVITY}
            WHERE (a.title ILIKE $1 OR a.related_to ILIKE $1)
                AND ($2::text IS NULL OR a.status = $2)
            ORDER BY a.due_at ASC NULLS LAST, a.id DESC
            LIMIT $3 OFFSET $4
        "
    )))
    .bind(query.pattern())
    .bind(status)
    .bind(pages.limit())
    .bind(pages.offset())
    .fetch_all(&state.db)
    .await?;

    Ok(Json(activities))
}

// [GET] api/v1/activities/{id}
pub async fn get_one(
    State(state): State<AppState>,
    _user: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<Json<Activity>> {
    Ok(Json(find(id, &state).await?))
}

// [POST] api/v1/activities
pub async fn create(
    State(state): State<AppState>,
    user: AuthUser,
    Json(input): Json<ActivityInput>,
) -> AppResult<(StatusCode, Json<Activity>)> {
    input.validate()?;

    let id: i64 = sqlx::query_scalar(
    "
            INSERT INTO activities (title, related_to, activity_type, due_at, status, notes, created_by)
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            RETURNING id
        ",
    )
    .bind(input.title.trim())
    .bind(input.related_to.trim())
    .bind(input.activity_type.trim())
    .bind(input.due_at)
    .bind(input.status.trim())
    .bind(input.notes.trim())
    .bind(user.user_id) // the creator is the signed-in user
    .fetch_one(&state.db)
    .await?;

    Ok((StatusCode::CREATED, Json(find(id, &state).await?)))
}

// [PUT] api/v1/activities/{id}
pub async fn update(
    State(state): State<AppState>,
    _user: AuthUser,
    Path(id): Path<i64>,
    Json(input): Json<ActivityInput>,
) -> AppResult<Json<Activity>> {
    input.validate()?;

    let result = sqlx::query(
        "UPDATE activities
         SET title = $1, related_to = $2, activity_type = $3,
             due_at = $4, status = $5, notes = $6
         WHERE id = $7",
    )
    .bind(input.title.trim())
    .bind(input.related_to.trim())
    .bind(input.activity_type.trim())
    .bind(input.due_at)
    .bind(input.status.trim())
    .bind(input.notes.trim())
    .bind(id)
    .execute(&state.db)
    .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("Activity not found"));
    }

    Ok(Json(find(id, &state).await?))
}

// [DELETE] api/v1/activities/{id}
pub async fn delete(
    State(state): State<AppState>,
    _user: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<StatusCode> {
    let result = sqlx::query("DELETE FROM activities WHERE id = $1")
        .bind(id)
        .execute(&state.db)
        .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("Activity not found"));
    }

    Ok(StatusCode::NO_CONTENT)
}

async fn find(id: i64, state: &AppState) -> AppResult<Activity> {
    sqlx::query_as::<_, Activity>(AssertSqlSafe(format!(
        "{SELECT_ACTIVITY} WHERE a.id = $1"
    )))
    .bind(id)
    .fetch_optional(&state.db)
    .await?
    .ok_or(AppError::NotFound("Activity not found"))
}

pub async fn complete(
    State(state): State<AppState>,
    _user: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<Json<Activity>>{
    let result = sqlx::query(
    "
            UPDATE  activities SET status = 'Completed'
            WHERE id = $1      
        "
    )
    .bind(id)
    .execute(&state.db)
    .await?;

    if result.rows_affected() == 0{
        return Err(AppError::NotFound("Activity Not Found"));
    }
    Ok(Json(find(id, &state).await?))
}