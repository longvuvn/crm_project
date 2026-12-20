use axum::{
    routing::{delete, get, post, put},
    Router,
};
use tower_http::{cors::CorsLayer, trace::TraceLayer};

use crate::handlers::health;
use crate::state::AppState;
use crate::handlers::users;
use crate::handlers::auth;

// Crate a router to handle all routes and apply middlewares
pub fn router(state: AppState) -> Router {
    let api = Router::new()
    
        // Health [GET] to check server alive
        .route("/health", get(health::health))

        // User Api [GET] and [POST] to get list and create user
        .route("/users", get(users::get_list_users).post(users::create_user))

        // User Api [DELETE] to delete user
        .route("/user/{id}", delete(users::delete_user))

        // Auth Api [POST] to login
        .route("/auth/login", post(auth::login))

        // Auth Api [GET] and [PUT] to who am i/ change information myself
        .route("/auth/me", get(auth::me).put(auth::update_me))

        // Auth Api [PUT] to change password
        .route("/auth/password", put(auth::change_password));


    Router::new()
        .nest("/api/v1", api)// every route will be prefixed with /api/v1
        .layer(CorsLayer::permissive()) // allow all origins, methods and headers
        .layer(TraceLayer::new_for_http())// log all requests and responses
        .with_state(state) // pass the state to all handlers
}