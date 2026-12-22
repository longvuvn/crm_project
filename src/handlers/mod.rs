// is the server alive check?
pub mod health;

// the team
pub mod users;

// Sign in and account setting
pub mod auth;

//leaders
pub mod leads;

// customers
pub mod customers;

// deals
pub mod deals;

// activities
pub mod activities;

//dashboard
pub mod dashboard;

// report
pub mod report;

use serde::Deserialize;


// Query String shared bt list endpoints: `?q=search text`
// Fill from ?q=...&stage=... (both optional).default = both empty
#[allow(dead_code)]
#[derive(Deserialize, Default)]
// the search options every list page can send
pub struct SearchQuery{
    pub q: Option<String>,
    pub stage: Option<String>,    
}

impl SearchQuery {
    pub fn pattern(&self) -> String {
        match self.q.as_deref().map(str::trim) {
            Some(text) if !text.is_empty() => format!("%{text}%"),
            _ => "%".to_string()
        }
    }
}

#[allow(dead_code)]
#[derive(Deserialize, Default)]
pub struct Pagination {
    pub page: Option<i64>,
    pub limit: Option<i64>
}

impl Pagination {
    const DEFAULT_LIMIT: i64 = 10;
    const MAX_LIMIT: i64 = 50;

    pub fn limit(&self) -> i64 {
        self.limit.unwrap_or(Self::DEFAULT_LIMIT).clamp(1, Self::MAX_LIMIT)
    }

    pub fn offset(&self) -> i64 {
        (self.page.unwrap_or(1).max(1) - 1) * self.limit()
    }
}





#[cfg(test)]
mod tests {

    
    use super::*;

    // test case with search empty
    #[test]
    fn empty_search_matches_everything(){
        let query = SearchQuery{
            q: Some("   ".into()),
            stage: None,
        };
        assert_eq!(query.pattern(), "%");
    } 

    // test case with search contain content
    #[test]
    fn search_text_is_wrapped() {
        let query = SearchQuery{
            q: Some("  acme  ".into()),
            stage: None
        };
        assert_eq!(query.pattern(), "%acme%");
    }
}
