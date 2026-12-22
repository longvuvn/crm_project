use axum::{Json, extract::{Path, Query, State}, http::StatusCode};
use chrono::{DateTime, Utc};

use serde::{Serialize,Deserialize};
use sqlx::{AssertSqlSafe, prelude::FromRow};

use crate::{auth::AuthUser, error::{AppError, AppResult, require}, handlers::{Pagination, SearchQuery}, state::AppState};


pub struct Deal {
    pub id: i64,
    pub name: String,
    
}