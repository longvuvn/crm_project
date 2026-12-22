// is the server alive check?
pub mod health;

// the team
pub mod users;

// Sign in and account setting
pub mod auth;

//leaders
pub mod leads;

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
