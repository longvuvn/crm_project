// Axum CRM API server
// Startup order: read config -> connect to Postgres -> run migrations
//   -> create the first admin (if needed) -> start HTTP server


use sqlx::postgres::PgPoolOptions;
use tracing_subscriber::EnvFilter;
mod error;
mod config;
mod state;
mod handlers;
mod router;
mod auth;
use crate::config::Config;
use crate::state::AppState;
use crate::router::routes;



#[tokio::main]
async fn main() {
    // Load variables from .env if file exist 
    dotenvy::dotenv().ok();

    // Subscribe to display log at the terminal
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env()
            .unwrap_or_else(|_| EnvFilter::new("info"))).init();

    // Load all settings from environment variables (.env)
    let config = Config::from_env();

    // Connect database
    let db = PgPoolOptions::new()
            .max_connections(10)
            .connect(&config.database_url)
            .await
            .expect("Failed to connect database");
    tracing::info!("Server will run on port {}", config.port);

    // read files migrations to create tables
    sqlx::migrate!("./migrations")
        .run(&db)
        .await
        .expect("Failed to run migrations");

    tracing::info!("database is ready");

    auth::create_first_admin(&db, &config).await.expect("Failed to create first admin");

    // Create the first state with database connection and jwt_secret
    let state = AppState { db, jwt_secret: config.jwt_secret.clone()};

    // Create the router with the state
    let app = routes::router(state);


    // Get Port from config and bind to
    let address = format!("0.0.0.0:{}", config.port);

    // Start the server
    let listener = tokio::net::TcpListener::bind(&address)
        .await.expect("could not bind to port");

    tracing::info!("Server is running on {}", address);

    // Start the server with the listener and app
    axum::serve(listener, app)
        .await
        .expect("Failed to start server");
}




