//leads: potential customer

use axum::{Json, extract::{Path, Query, State}, http::StatusCode};
use chrono::{DateTime, Utc};

use serde::{Serialize,Deserialize};
use sqlx::{AssertSqlSafe, prelude::FromRow};

use crate::{auth::AuthUser, error::{AppError, AppResult, one_of, require}, handlers::{SearchQuery, customers::Customer}, state::AppState};


#[derive(Serialize, FromRow)]
pub struct Lead {
    pub id: i64,
    pub name: String,
    pub company: String,
    pub email: String,
    pub phone: String,
    pub source: String,
    pub stage: String,
    pub status: String,
    pub created_at: DateTime<Utc>
}

#[derive(Deserialize)]
pub struct LeadInput {
    pub name: String,

    #[serde(default)]
    pub company: String,

    #[serde(default)]
    pub email: String,

    #[serde(default)]
    pub phone: String,

    pub source: String,
    pub stage: String,
    pub status: String
}
pub const SOURCE: &[&str] = &["Website", "Referral", "Social Media", "Email", "Cold Call", "Other"];
pub const STAGE: &[&str] = &["New", "Contacted", "Qualified", "Unqualified"];
pub const STATUS: &[&str] = &["Active", "Inactive"];
pub const LEAD_COLUMNS: &str = "id, name, company, email, phone, source, stage, status, created_at";


// to validate lead input
impl LeadInput {
    fn validate(&self) -> AppResult<()> {
        require(&self.name, "Name")?;
        one_of(&self.source, SOURCE, "Source")?;
        one_of(&self.stage, STAGE, "Stage")?;
        one_of(&self.status, STATUS, "Status")
    } 
}



// [GET] api/v1/leads?q= - to get all leads
pub async fn get_all(
    State(state) : State<AppState>,
    // must be signed in 
    _user: AuthUser,
    // The ?q= search test
    Query(query): Query<SearchQuery>,
) -> AppResult<Json<Vec<Lead>>>{
    // Use ILIKE to without discrimination
    let leads = sqlx::query_as::<_, Lead>(AssertSqlSafe(format!(
        "   SELECT {} 
            FROM leads 
            WHERE name ILIKE $1 OR company ILIKE $1 OR email ILIKE $1
            ORDER BY created_at DESC
        ",
        LEAD_COLUMNS
    )))
        // $1: the pattern, like "%acme%"
        .bind(query.pattern())
        // Read every matching now
        .fetch_all(&state.db)
        // Wait
        .await?;
    // Send the lest leads
    Ok(Json(leads))
}


// [GET] api/v1/leads/{id} - to get one lead
pub async fn get_one(
    State(state) : State<AppState>,
    _user: AuthUser,
    Path(id) : Path<i64>
) -> AppResult<Json<Lead>>{
    Ok(Json(find(id, &state).await?))
}


// [POST] api/v1/leads - to create lead
pub async fn create(
    State(state) : State<AppState>,
    _user: AuthUser,
    Json(input) : Json<LeadInput>
) -> AppResult<(StatusCode, Json<Lead>)> {
    input.validate()?;
    let lead =  sqlx::query_as::<_, Lead>(
        AssertSqlSafe(format!(
            "   INSERT INTO leads(name, company, email, phone, source, stage, status)
                VALUES ($1, $2, $3, $4 ,$5, $6, $7) 
                RETURNING {LEAD_COLUMNS}
            "
    )))
        // $1: the name, without stray spaces
        .bind(input.name.trim())
        // $2: the company, without stray spaces
        .bind(input.company.trim())
        // $3: the email, without stray spaces
        .bind(input.email.trim())
        // $4: the phone, without stray spaces
        .bind(input.phone.trim())
        // $5: the source, without stray spaces
        .bind(input.source.trim())
        // $6: the stage, without stray spaces
        .bind(input.stage.trim())
        // $7: the status, without stray spaces
        .bind(input.status.trim())
        // Zero or new lead
        .fetch_one(&state.db)
        // Wait
        .await?;
        
    // 201 Created, plus the new lead
    Ok((StatusCode::CREATED, Json(lead)))
}

// [POST] api/v1/leads/{id}/convert 
pub async fn convert(
    State(state) : State<AppState>,
    _user: AuthUser,
    Path(id): Path<i64>
) -> AppResult<(StatusCode, Json<Customer>)> {
    
    // Open Transaction
    let mut tx = state.db.begin().await?;

    let lead = sqlx::query_as::<_, Lead>(
    "
            DELETE FROM leads WHERE id = $1 RETURNING *        
        "
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or(AppError::NotFound("Lead"))?;

    let customer = sqlx::query_as::<_, Customer>(AssertSqlSafe(format!(
        "
            INSERT INTO customers(name, company, email, phone, notes)
            VALUES ($1, $2, $3, $4 ,$5)
            RETURNING *
        "
    )))
    .bind(&lead.name)
    .bind(&lead.company)
    .bind(&lead.email)
    .bind(&lead.phone)
    .fetch_one(&mut *tx)
    .await?;

    // Commit both action
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(customer)))

}

// [PUT] api/v1/leads/{id} - to update lead by id
pub async fn update(
    State(state) : State<AppState>,
    _user: AuthUser,
    Path(id): Path<i64>,
    Json(input) : Json<LeadInput>
) -> AppResult<Json<Lead>>{
    input.validate()?;
    let lead = sqlx::query_as::<_, Lead>(
    AssertSqlSafe(format!(
            "
                UPDATE leads
                SET name = $1, company = $2, email = $3, phone = $4, source = $5, stage = $6, status = $7
                WHERE id = $8
                RETURNING {LEAD_COLUMNS}
            "
    )))
        // $1: the name, without stray spaces
        .bind(input.name.trim())
        // $2: the company, without stray spaces
        .bind(input.company.trim())
        // $3: the email, without stray spaces
        .bind(input.email.trim())
        // $4: the phone, without stray spaces
        .bind(input.phone.trim())
        // $5: the source, without stray spaces
        .bind(input.source.trim())
        // $6: the stage, without stray spaces
        .bind(input.stage.trim())
        // $7: the status, without stray spaces
        .bind(input.status.trim())
        // $8: the id
        .bind(id)
        // Zero rows if that id doesn't exist
        .fetch_optional(&state.db)
        // Wait
        .await?
        // It not found
        .ok_or(AppError::NotFound("Lead not found"))?;

    Ok(Json(lead))
}


// [DELETE] api/v1/leads/{id} - to delete lead by id
pub async fn delete(
    State(state) : State<AppState>
    , _user: AuthUser,
    Path(id) : Path<i64>
) -> AppResult<StatusCode>{

    let result = sqlx::query(
    "
            DELETE FROM leads WHERE id = $1
        "
    )
    // $1: the id
    .bind(id)
    // Run it
    .execute(&state.db)
    // Wait
    .await?;

    // Nothing Delete
    if result.rows_affected() == 0 {
        // It didn't exist
        return Err(AppError::NotFound("Lead Not Found"))?;
    }

    // 204 Done
    Ok(StatusCode::NO_CONTENT)
}



async fn find(id: i64, state: &AppState) -> AppResult<Lead>{
    // Find them by sql
    sqlx::query_as::<_, Lead>(AssertSqlSafe(format!(
        "SELECT {LEAD_COLUMNS} FROM leads WHERE id = $1"
    )))
        // $1: the id
        .bind(id)
        // Zero or one now
        .fetch_optional(&state.db)
        //Wait
        .await?
        // A ticket for deleted user is no good: 401
        .ok_or(AppError::UnAuthorized)
}