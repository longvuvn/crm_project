// teams and users. everyone can see their own team but
// only admins can add or remove people.


use axum::{Json, extract::{Path, State}, http::StatusCode};
use chrono::{DateTime, Utc};

//Deserialize use to parse Json -> Struct, for receive data from client
//Serialize use to parse Struct -> Json, for response data to client
use serde::{Serialize, Deserialize};
use sqlx::{AssertSqlSafe, prelude::FromRow};

use crate::{auth::{AuthUser, hash_password}, error::{AppError, AppResult, one_of, require}, state::{AppState}};



#[derive( Debug, Clone, Serialize, FromRow)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub role: String,
    pub created_at: DateTime<Utc>,
}


#[derive( Debug, Clone, Serialize, Deserialize)]
pub struct NewUser{
    pub name: String,
    email: String,
    password: String,
    role: String,
}


pub const USER_COLUMNS: &str = "id, name, email, password_hash, role, created_at";

// [GET] api/v1/users -to list all users
pub async fn get_list_users(
    State(state): State<AppState>,
    _user: AuthUser
) -> AppResult<Json<Vec<User>>>{
        let users = sqlx::query_as::<_, User>(AssertSqlSafe(format!(
            "SELECT {} FROM users ORDER BY name",
            USER_COLUMNS
        ))).fetch_all(&state.db).await?;
        Ok(Json(users))
}

// [POST] api/v1/users - to create a new user (only admin can do this)
pub async fn create_user(
    State(state): State<AppState>,
    user: AuthUser, 
    Json(input): Json<NewUser>
) -> AppResult<(StatusCode, Json<User>)>{
    user.require_admin()?;
    
    require(&input.name, "Name")?;
    require(&input.email, "Email")?;
    one_of(&input.role, &["admin", "member"], "Role")?;

    if input.password.len() < 8 {
        return Err(AppError::BadRequest("Password must be at least 8 characters".to_string()));
    }

    let created = sqlx::query_as::<_, User>(AssertSqlSafe(format!(
        "   INSERT INTO users(name, email, password_hash, role)
            VALUES($1, $2, $3, $4)
            RETURNING {USER_COLUMNS}
        "
    )))
        .bind(input.name.trim())
        .bind(input.email.trim().to_lowercase())
        .bind(hash_password(&input.password)?)
        .bind(&input.role)
        .fetch_one(&state.db)
        .await?;
    Ok((StatusCode::CREATED, Json(created)))
}

// [DELETE] api/v1/users/:id - to delete a user (only admin can do this)
pub async fn delete_user(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<i64>
) -> AppResult<(StatusCode)>{
    user.require_admin()?;

    if user.user_id == id {
        return Err(AppError::BadRequest("cannot delete yourself".to_string()));
    }

    let result  = sqlx::query(
        "DELETE * FROM users WHERE id = $1" 
    ).bind(id).execute(&state.db).await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("User Not Found".into()));
    }
    Ok(StatusCode::NO_CONTENT)
}