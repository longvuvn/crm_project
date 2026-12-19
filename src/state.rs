use sqlx::PgPool;


// Application state to hold database connection and jwt_secret
#[allow(dead_code)]
#[derive(Clone)]
pub struct AppState{
   pub db : PgPool,
   pub jwt_secret: String,
}


