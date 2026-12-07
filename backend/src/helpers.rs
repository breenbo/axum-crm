use serde::Deserialize;

// query string shared by list endpoints to allow search: "?q=search_text"
// fill from ?q=...&stage=..., both optional, default both empty
#[derive(Deserialize, Default)]
pub struct SearchQuery {
    q: Option<String>,
    stage: Option<String>,
}
impl SearchQuery {
    pub fn pattern(&self) -> String {
        match self.q.as_deref().map(|s| s.trim()) {
            Some(text) if !text.is_empty() => format!("%{text}%"), // to be used in the sql query
            // "ILIKE %{text}%"
            _ => "%".to_string(),
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn empty_search_match_everything() {
        let query = SearchQuery {
            q: Some("     ".to_string()),
            stage: None,
        };
        assert_eq!(query.pattern(), "%".to_string());
    }

    #[test]
    fn search_term_wrapped() {
        let query = SearchQuery {
            q: Some("   search  ".into()),
            stage: None,
        };
        assert_eq!(query.pattern(), "%search%".to_string());
    }
}
