// Sign in, current user, and account settings


// The backpack, status code, Json
use axum::{extract::State, http::StatusCode, Json};
// Covert to and from Json
use serde::{Serialize, Deserialize};
// For the two queries that use our USER_COLUMNS constant
use sqlx::{AssertSqlSafe};

// Own our tools
use crate::auth::{create_token, hash_password, verify_password, AuthUser};
use crate::error::{AppError, AppResult, require};
use crate::handlers::users::{User, USER_COLUMNS};
use crate::state::{AppState};


// Read from Json
#[derive(Deserialize)]
pub struct LoginInput{
    pub email: String,
    pub password: String,
}


// Send as Json
#[derive(Serialize)]
pub struct LoginResponse{
    pub token: String,
    pub user: User,
}

// Fill in from a database row
#[derive(sqlx::FromRow)]
//Just what login needs to check the password(never send out)
struct UserWithHash{
    id: i64,
    role: String,
    password_hash: String,
}


// [POST] api/v1/auth/login
pub async fn login(
    // The backpack
    State(state): State<AppState>,
    // input form login
    Json(input) : Json<LoginInput> 
) -> AppResult<(Json<LoginResponse>)>{
    // Tidy the email the same way we stored it
    let email = input.email.trim().to_lowercase();

    // Find the user with that email, if any
    let found = sqlx::query_as::<_, UserWithHash>(
        "SELECT id, role, password_hash FROM users WHERE email = $1",
    )
        // $1: the email
        .bind(&email)
        // Zero or one row: an Option
        .fetch_optional(&state.db)
        // Wait
        .await?;

    // Same message for "no such user" and "wrong password" so attackers can't tell which
    let found = match found {
        // The user exist AND the password matches: carry on with u
        Some(u) if verify_password(&input.password, &u.password_hash) => u,
        // Anything else: the same message either way
        _ => return Err(AppError::BadRequest("Incorrect email or password".into())),
    };

    // Make their ticket
    let token = create_token(found.id, &found.role, &state.jwt_secret)?;
    // Load their public details
    let user = find_user(&state, found.id).await?;
    //send both back
    Ok(Json(LoginResponse { token, user}))
}

// [GET] api/v1/auth/me
pub async fn me(
    // The backpack
    State(state):State<AppState>,
    // Who's user
    user:AuthUser
) -> AppResult<Json<User>> {
    // Look up the signed-in and send them back
    Ok(Json(find_user(&state, user.user_id).await?))
}


// Read from Json
#[derive(Deserialize)]
pub struct UpdateUser{
    pub name: String,   
}

// [PUT] api/v1/auth/me
pub async fn update_me(
    // The backpack
    State(state) : State<AppState>, 
    user:AuthUser, 
    // The Json Body
    Json(input) : Json<UpdateUser>
)-> AppResult<Json<User>>{
    // require input name (name not null)
    require(&input.name, "Name")?;
    // save it and get the updated row back
    let updated = sqlx::query_as::<_, User>(AssertSqlSafe(format!(
        "UPDATE users SET name = $1 WHERE id = $2 RETURNING {USER_COLUMNS} "
    )))
        // $1: the new name
        .bind(input.name.trim())
        // $2: whose name
        .bind(user.user_id)
        // read the update now
        .fetch_one(&state.db)
        //wait
        .await?;
    // Send it back
    Ok(Json(updated))
}

// Read from Json
#[derive(Deserialize)]
pub struct ChangePassword{
    pub current_password: String,
    pub new_password: String
}

// [PUT] api/v1/auth/password
pub async fn change_password(
    // The backpack
    State(state) : State<AppState>, 
    // Who's asking
    user:AuthUser, 
    // The Json body
    Json(input) : Json<ChangePassword>
) -> AppResult<StatusCode>{
    // New Password need +8 characters
    if input.new_password.len() < 8 {
        // Say why
        return Err(AppError::BadRequest("New Password must be at least 8 characters".into()));
    }  

    // Read their current scrambled password
    let current_hash: String = sqlx::query_scalar(
        "SELECT password_hash FROM users Where id = $1"
    )
        // $1: The id
        .bind(user.user_id)
        // Exactly one value
        .fetch_one(&state.db)
        //Wait
        .await?;
    

    // Current password must be right
    if !verify_password(&input.current_password, &current_hash) {
        // It wasn't 
        return Err(AppError::BadRequest("Current Password is incorrect".into()));
    }

    // Save the new scrambled password
    sqlx::query("UPDATE users SET password_hash $1 WHERE id = $2")
    // $1: the new password_hash
    .bind(hash_password(&input.new_password)?)
    //$2: the id
    .bind(user.user_id)
    // Run it
    .execute(&state.db)
    .await?;

    // 204: Done
    Ok(StatusCode::NO_CONTENT)

}

// function find_user
async fn find_user(state: &AppState, id: i64) -> AppResult<User>{
    // Find them by sql
    sqlx::query_as::<_, User>(AssertSqlSafe(format!(
        "SELECT {USER_COLUMNS} FROM users WHERE id = $1"
    )))
        // $1: the id
        .bind(id)
        // Zero or one now
        .fetch_optional(&state.db)
        // Wait
        .await?
        // A ticket for deleted user is no good: 401
        .ok_or(AppError::UnAuthorized)
}