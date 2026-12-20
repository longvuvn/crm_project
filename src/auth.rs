// authentication
// password hashing
// jwt token 
// `AuthUser` extractor

use argon2::{
    Argon2, password_hash::{PasswordHasher, PasswordVerifier, phc::PasswordHash}
};
use axum::{
    extract::{FromRequestParts},
    http::request::Parts,
};
use chrono::{Duration, Utc};
use jsonwebtoken::{DecodingKey, EncodingKey, Header, Validation, decode, encode, Algorithm};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use crate::config::Config;
use crate::error::{AppError, AppResult};
use crate::state::AppState;


//last 24 hours
const TOKEN_LIFETIME_LIMIT: i64 = 24;

// --- passwords ---
pub fn hash_password(password: &str) -> AppResult<String> {
    let argon2 = Argon2::default();
    let password_hash = argon2.hash_password(password.as_bytes())
        .map(|hash| hash.to_string())
        .map_err(|err| AppError::Internal(err.to_string()));
    return password_hash;
}


// verify password against stored hash
pub fn verify_password(password: &str, stored_hash: &str) -> bool {
    let argon2 = Argon2::default();
    let parsed_hash = PasswordHash::new(stored_hash);
    match parsed_hash {
        Result::Ok(parsed) => argon2
            .verify_password(password.as_bytes(), &parsed)
            .is_ok(),
        Result::Err(_) => false,
    }
} 


// --- jwt token ---
#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    sub: String,
    role: String,
    exp: usize,
}

// make a signed ticket for a user 
pub fn create_token(user_id: i64, role: &str, secret: &str) -> AppResult<String>{
    let expires = Utc::now() + Duration::hours(TOKEN_LIFETIME_LIMIT);
    let claims = Claims {
        sub: user_id.to_string(),
        role: role.to_string(),
        exp: expires.timestamp() as usize,
    };

    let key = EncodingKey::from_secret(secret.as_bytes())
        .map_err(|err| AppError::Internal(err.to_string()))?;

    encode(&Header::default(), &claims, &key)
        .map_err(|err| AppError::Internal(err.to_string()))
}

// decode a token and return the claims if valid
pub fn decode_token(token: &str, secret: &str) -> AppResult<Claims> {

    // verify signature
    let key = DecodingKey::from_secret(secret.as_ref())
        .map_err(|_| AppError::UnAuthorized)?;

    // decode and verify expiration
    let token_message = decode::<Claims>(
        &token, 
        &key, 
        &Validation::new(Algorithm::HS256)
    ).map_err(|_| AppError::UnAuthorized)?;

    Ok(token_message.claims)
}


// create first admin
pub struct AuthUser {
    pub user_id: i64,
    pub role: String,
}

impl AuthUser {
    pub fn require_admin(&self) -> AppResult<()> {
        if self.role != "admin" {
            return Err(AppError::UnAuthorized);
        }
        Ok(())
    }
}


impl FromRequestParts<AppState> for AuthUser {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState,) -> Result<Self, Self::Rejection>{
        let token = parts
            .headers
            .get("Authorization")
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.strip_prefix("Bearer "))
            .ok_or(AppError::UnAuthorized)?;

        let claims = decode_token(token, &state.jwt_secret)?;
        Ok(AuthUser {
            user_id: claims.sub.parse().map_err(|_| AppError::UnAuthorized)?,
            role: claims.role,
        })
    }
}

pub async fn create_first_admin(db: &PgPool, config: &Config) -> AppResult<()> {
    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users WHERE role = 'admin'")
        .fetch_one(db)
        .await?;

    if count > 0 {
        return Ok(());
    }

    let hash = hash_password(&config.admin_password)?;

    sqlx::query("INSERT INTO users (name, email, password_hash, role) \
        VALUES ($1, $2, $3, 'admin')",
    ).bind(&config.admin_name)
    .bind(&config.admin_email)
    .bind(hash)
    .execute(db)
    .await?;

    tracing::info!("Created first admin user {}", config.admin_email);
    Ok(())
}