use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json
};

use serde_json::json;

// definition errors
#[allow(dead_code)] // to avoid warning for unused variants
#[derive(Debug)]
pub enum AppError{
    BadRequest(String),
    UnAuthorized,
    Forbidden,
    NotFound(&'static str),
    Conflict(String),
    Internal(String)
}

// create type error response
pub type AppResult<T> = Result<T, AppError>;

// convert error into response 
impl IntoResponse for AppError{
    fn into_response(self) -> Response{
        let (status, message) = match self{
            AppError::BadRequest(msg) => (StatusCode::BAD_REQUEST, msg),
            AppError::UnAuthorized => (StatusCode::UNAUTHORIZED, "Please sign in".to_string()),
            AppError::Forbidden => (StatusCode::FORBIDDEN, "You can not access to resource".to_string()),
            AppError::NotFound(msg) => (StatusCode::NOT_FOUND, format!("Not Found with {}", msg.to_string())),
            AppError::Conflict(msg) => (StatusCode::CONFLICT, msg),
            AppError::Internal(msg) => {
                // write detail error into log server, don't leak important information outside
                tracing::error!("Internal error: {msg}");
                (StatusCode::INTERNAL_SERVER_ERROR,"Something went wrong".to_string(),)
            } 
        };
        let body = Json(json!({"error": message}));
        (status, body).into_response()
    }
}

// convert sqlx error into AppError
impl From<sqlx::Error> for AppError {
    fn from(err: sqlx::Error) -> Self {
        match &err {
            // 404
            sqlx::Error::RowNotFound => AppError::NotFound("record"),

            // The only one branch Database, classify inside
            sqlx::Error::Database(db) => {
                if db.is_unique_violation() {
                    // 409
                    AppError::Conflict("Record already exists".to_string())
                } else if db.is_check_violation() || db.is_foreign_key_violation() {
                    // 400
                    AppError::BadRequest("Invalid input".to_string())
                } else {
                    AppError::Internal(err.to_string())
                }
            }

            // 500, just write log detail
            _ => AppError::Internal(err.to_string()),
        }
    }
}


// helper functions to validate input
#[allow(dead_code)]
pub fn one_of (value: &str, allowed: &[&str], field: &str) -> AppResult<()> {
    if allowed.contains(&value){
        Ok(())
    }else {
        Err(AppError::BadRequest(format!("{field} must be one of {}", allowed.join(" ,"))))
    }
}

// helper function to validate input
#[allow(dead_code)]
pub fn require(value: &str, field: &str) -> AppResult<()>{
    if value.trim().is_empty(){
        Err(AppError::BadRequest(format!("{field} is require")))
    }else {
        Ok(())
    }
}



// Tests for the helper functions
#[cfg(test)]
mod test{
    use super::*;

    #[test]
    // blank text should be rejected
    fn blank_text_rejected() {
        assert!(require(" ", "Name").is_err());
        assert!(require("Sarah", "Name").is_ok());
    }


    #[test]
    // only listed values should pass
    fn only_listed_values_pass(){
        assert!(one_of("Sarah", &["Sarah", "John"], "Name").is_ok());
        assert!(one_of("Mary", &["Sarah", "John"], "Name").is_err());
    }
}
//Error
//400 -> you send something wrong (bad request)
//401 -> you are not authorized
//403 -> you are not allowed
//404 -> resource not found
//409 -> conflict / already exists
//500 -> internal server error (something went wrong with our api)