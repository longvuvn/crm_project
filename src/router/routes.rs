use axum::{
    routing::{delete, get, post, put},
    Router,
};
use tower_http::{cors::CorsLayer, trace::TraceLayer};

use crate::handlers::health;
use crate::state::AppState;
use crate::handlers::users;
use crate::handlers::auth;
use crate::handlers::leads;
use crate::handlers::deals;
use crate::handlers::customers;
use crate::handlers::activities;
use crate::handlers::dashboard;
use crate::handlers::report;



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
        .route("/auth/password", put(auth::change_password))

        // Leads Api [GET] and [POST] get all leads with search and create new lead
        .route("/leads", get(leads::get_all).post(leads::create))

        // Leads Api [GET], [PUT], [DELETE] get one a lead, update lead and delete lead by id
        .route("/leads/{id}", get(leads::get_one).put(leads::update).delete(leads::delete))

        // Leads Api [POST] convert from customer to lead
        .route("/leads/{id}/convert", post(leads::convert))
        
        // Customer Api [GET] and [POST] get all customers and create new customer
        .route("/customers", get(customers::get_all).post(customers::create))
        
        // Customer Api [GET], [PUT], [DELETE] get one a customer, update customer and delete customer by id
        .route("/customer/{id}", get(customers::get_one).put(customers::update).delete(customers::delete))

        // Deals Api [GET] and [POST] get all deals with search/filter and create new deal
        .route("/deals", get(deals::get_all).post(deals::create))

        // Deals Api [GET], [PUT], [DELETE] get one deal, update deal and delete deal by id
        .route("/deals/{id}", get(deals::get_one).put(deals::update).delete(deals::delete))

        // Activities [GET], [POST] get all and create new a activity
        .route("/activities", get(activities::get_all).post(activities::create))

        // Activities [GET], [PUT], [DELETE] get one activity, update and delete activity by id
        .route("/activities/{id}", get(activities::get_one).put(activities::update).delete(activities::delete))

        // Activities [PUT] when activities complete
        .route("/activities/{id}/complete", put(activities::complete))

        // Dashboard Api [GET] summary statistics
        .route("/dashboard", get(dashboard::summary))

        // Reports Api [GET] and [POST] get all reports and create new report
        .route("/reports", get(report::list).post(report::create))

        // Reports Api [GET], [DELETE] get one report with summary and delete report by id
        .route("/reports/{id}", get(report::get).delete(report::delete));


    Router::new()
        .nest("/api/v1", api)// every route will be prefixed with /api/v1
        .layer(CorsLayer::permissive()) // allow all origins, methods and headers
        .layer(TraceLayer::new_for_http())// log all requests and responses
        .with_state(state) // pass the state to all handlers
}