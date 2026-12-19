use axum::{routing::get, Router};
use tower_http::{cors::CorsLayer, trace::TraceLayer};

use crate::handlers::health;
use crate::state::AppState;


// Crate a router to handle all routes and apply middlewares
pub fn router(state: AppState) -> Router {
    let api = Router::new()
        .route("/health", get(health::health));

    Router::new()
        .nest("/api/v1", api)// every route will be prefixed with /api/v1
        .layer(CorsLayer::permissive()) // allow all origins, methods and headers
        .layer(TraceLayer::new_for_http())// log all requests and responses
        .with_state(state) // pass the state to all handlers
}