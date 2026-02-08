use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentMetadata {
    pub title: String,
    pub authors: Vec<String>,
    pub creator: String,
    pub created_at: DateTime<Utc>,
    pub modified_at: DateTime<Utc>,
    pub word_count: u64,
    pub character_count: u64,
}

impl Default for DocumentMetadata {
    fn default() -> Self {
        let now = Utc::now();
        Self {
            title: String::from("Untitled"),
            authors: Vec::new(),
            creator: String::from("WordProcessor"),
            created_at: now,
            modified_at: now,
            word_count: 0,
            character_count: 0,
        }
    }
}
