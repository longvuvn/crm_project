use axum::{Json, extract::{Path, Query, State}, http::StatusCode};
use chrono::{DateTime, Utc};

use serde::{Serialize,Deserialize};
use sqlx::{AssertSqlSafe, prelude::FromRow};

use crate::{auth::AuthUser, error::{AppError, AppResult, require}, handlers::{Pagination, SearchQuery}, state::AppState};


#[derive(Serialize, FromRow)]
pub struct Customer {
    pub id: i64,
    pub name: String,
    pub company: String,
    pub email: String,
    pub phone: String,
    pub notes: String,
    pub created_at: DateTime<Utc>
}

#[derive(Deserialize)]
pub struct CustomerInput {
    #[serde(default)]
    pub name: String,

    #[serde(default)]
    pub company: String,

    #[serde(default)]
    pub email: String,

    #[serde(default)]
    pub phone: String,

    #[serde(default)]
    pub notes: String,
}

// to validate customer input
impl CustomerInput {
    fn validate(&self) -> AppResult<()> {
        require(&self.name, "Name")?;
        require(&self.company, "Company")?;
        require(&self.email, "Email")?;
        require(&self.phone, "Phone")
    }
}

pub const CUSTOMER_COLUMNS: &str = "id, name, company, email, phone, notes, created_at";



// [GET] get list customers
pub async fn get_all(
    State(state) : State<AppState>,
    _user:AuthUser,
    Query(query) : Query<SearchQuery>,
    Query(page): Query<Pagination>,
) -> AppResult<Json<Vec<Customer>>>{

    let customers = sqlx::query_as::<_, Customer>(AssertSqlSafe(format!(
        "
            SELECT {CUSTOMER_COLUMNS}
            FROM customers
            WHERE name ILIKE $1 OR company ILIKE $1 OR email ILIKE $1
            ORDER BY created_at DESC
            LIMIT $2 OFFSET $3
        "
    )))
    .bind(query.pattern())
    .bind(page.limit())
    .bind(page.offset())
    .fetch_all(&state.db)
    .await?;
    Ok(Json(customers))
}


// [GET] get one customer
pub async fn get_one(
    State(state) : State<AppState>,
    _user:AuthUser,
    Path(id): Path<i64>
)-> AppResult<Json<Customer>>{
    Ok(Json(find(id, &state).await?))
}

// [POST] create a new customer
pub async fn create(
    State(state) : State<AppState>,
    _user:AuthUser,
    Json(input): Json<CustomerInput>
) -> AppResult<(StatusCode, Json<Customer>)> {
    input.validate()?;
    let customer =sqlx::query_as::<_, Customer>(AssertSqlSafe(format!(
        "
            INSERT INTO customers(name, company, email, phone, notes)
            VALUES ($1, $2, $3, $4 ,$5)
            RETURNING {CUSTOMER_COLUMNS}
        "
    )))
    .bind(input.name.trim())
    .bind(input.company.trim())
    .bind(input.email.trim())
    .bind(input.phone.trim())
    .bind(input.notes.trim())
    .fetch_one(&state.db)
    .await?;
    Ok((StatusCode::CREATED, Json(customer)))
}

// [PUT] update customer
pub async fn update(
    State(state) : State<AppState>,
    _user:AuthUser,
    Path(id) : Path<i64>,
    Json(input): Json<CustomerInput>
) -> AppResult<Json<Customer>> {
    input.validate()?;
    let customer = sqlx::query_as::<_, Customer>(AssertSqlSafe(format!(
        "
            UPDATE customers
            SET name = $1, company = $2, email = $3, phone = $4, notes = $5  
            WHERE id = $6
            RETURNING {CUSTOMER_COLUMNS}
        "
    )))
    .bind(input.name.trim())
    .bind(input.company.trim())
    .bind(input.email.trim())
    .bind(input.phone.trim())
    .bind(input.notes.trim())
    .bind(id)
    .fetch_optional(&state.db)
    .await?
    .ok_or(AppError::NotFound("Customer Not Found"))?;
    Ok(Json(customer))
}

// [DELETE] delete customer
pub async fn delete(
    State(state) : State<AppState>,
    _user:AuthUser,
    Path(id) : Path<i64>,
) -> AppResult<StatusCode>{
    let customer = sqlx::query(
        "
            DELETE FROM customers WHERE id = $1
        "
    )
    .bind(id)
    .execute(&state.db)
    .await?;

    if customer.rows_affected() == 0 {
        return Err(AppError::NotFound("Customer Not Found"))?;
    }

    Ok(StatusCode::NO_CONTENT)
}

// function find
async fn find(id: i64, state: &AppState) -> AppResult<Customer> {
    sqlx::query_as::<_, Customer>(AssertSqlSafe(format!(
        "SELECT {CUSTOMER_COLUMNS} FROM customers WHERE id = $1"
    )))
        .bind(id)
        .fetch_optional(&state.db)
        .await?
        .ok_or(AppError::NotFound("Customer Not Found"))
}
