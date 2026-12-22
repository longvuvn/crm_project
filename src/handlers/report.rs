use axum::extract::Path;
use axum::http::StatusCode;
use axum::{extract::State, Json};
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{AssertSqlSafe, PgPool};


use crate::auth::AuthUser;
use crate::error::{AppError, AppResult};


use crate::{AppState};

#[derive(Serialize, sqlx::FromRow)]
pub struct Report {
    pub id: i64,
    pub title: String,
    pub date_from: NaiveDate,
    pub date_to: NaiveDate,
    pub created_by_name: Option<String>,
    pub created_at: DateTime<Utc>,
}

const SELECT_REPORT: &str = "
    SELECT r.id, r.title, r.date_from, r.date_to,
            u.name AS created_by_name, r.created_at
    FROM reports r
    LEFT JOIN users u ON u.id = r.created_by";

#[derive(Serialize, sqlx::FromRow)]
pub struct Summary {
    pub new_leads: i64,
    pub new_customers: i64,
    pub deals_won: i64,
    pub revenue_won: f64,
    pub deals_lost: i64,
}

#[derive(Serialize)]
pub struct ReportWithSummary {
    pub report: Report,
    pub summary: Summary,
}

#[derive(Deserialize)]
pub struct ReportInput {
    pub title: String,
    pub date_from: NaiveDate,
    pub date_to: NaiveDate,
}

pub async fn list(
    State(state): State<AppState>,
    _user: AuthUser,
) -> AppResult<Json<Vec<Report>>>{
    let reports = sqlx::query_as::<_, Report>(AssertSqlSafe(format!(
        "{SELECT_REPORT} ORDER BY r.created_at DESC"
    ))).fetch_all(&state.db).await?;

    Ok(Json(reports))
}

async fn find_report(db: &PgPool, id: i64) -> AppResult<Report> {
    let report = sqlx::query_as::<_, Report>(AssertSqlSafe(format!(
        "{SELECT_REPORT} WHERE r.id = $1"
    )))
    .bind(id)
    .fetch_one(db)
    .await?;

    Ok(report)
}

pub async fn get(
    State(state): State<AppState>,
    _user: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<Json<ReportWithSummary>> {
    let report = find_report(&state.db, id).await?;

    let summary = sqlx::query_as::<_, Summary>(
        "SELECT
            (SELECT COUNT(*) FROM leads
                WHERE created_at::date BETWEEN $1 AND $2) AS new_leads,
            (SELECT COUNT(*) FROM customers
                WHERE created_at::date BETWEEN $1 AND $2) AS new_customers,
            COUNT(*) FILTER (WHERE stage = 'Won') AS deals_won,
            COALESCE(SUM(amount) FILTER (WHERE stage = 'Won'), 0)::float8 AS revenue_won,
            COUNT(*) FILTER (WHERE stage = 'Lost') AS deals_lost
         FROM deals
         WHERE COALESCE(expected_close::date, created_at::date) BETWEEN $1 AND $2",
    )
    .bind(report.date_from)
    .bind(report.date_to)
    .fetch_one(&state.db)
    .await?;

    Ok(Json(ReportWithSummary { report, summary }))
}

pub async fn create(
    State(state): State<AppState>,
    user: AuthUser,
    Json(input): Json<ReportInput>,
) -> AppResult<(StatusCode, Json<Report>)> {
    let title = input.title.trim();
    if title.is_empty() || input.date_from > input.date_to {
        return Err(AppError::BadRequest("Invalid title or date range".into()));
    }

    let id: i64 = sqlx::query_scalar(
        "INSERT INTO reports (title, date_from, date_to, created_by)
         VALUES ($1, $2, $3, $4)
         RETURNING id",
    )
    .bind(title)
    .bind(input.date_from)
    .bind(input.date_to)
    .bind(user.user_id)
    .fetch_one(&state.db)
    .await?;

    let report = find_report(&state.db, id).await?;
    Ok((StatusCode::CREATED, Json(report)))
}

pub async fn delete(
    State(state): State<AppState>,
    _user: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<StatusCode> {
    let result = sqlx::query("DELETE FROM reports WHERE id = $1")
        .bind(id)
        .execute(&state.db)
        .await?;

    if result.rows_affected() == 0 {
        return Err(sqlx::Error::RowNotFound.into());
    }

    Ok(StatusCode::NO_CONTENT)
}