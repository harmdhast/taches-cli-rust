use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct Task {
    pub id: u32,
    pub title: String,
    pub done: bool,
    pub due_date: Option<DateTime<Utc>>,
}

impl Task {
    pub fn new(id: u32, title: &str, date: Option<DateTime<Utc>>) -> Task {
        Task {
            id,
            title: title.to_string(),
            done: false,
            due_date: date,
        }
    }
}
