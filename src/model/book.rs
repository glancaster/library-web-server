use crate::api::CreateBook;
use chrono::{DateTime, Utc};
use log::info;
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct Book {
    pub id: i32,
    pub title: String,
    pub author: String,
    pub publication_year: i32,
    pub isbn: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Book {
    pub fn new(data: CreateBook, created_at: DateTime<Utc>, id: i32) -> Self {
        let title = data.title;
        let author = data.author;
        let publication_year = data.pub_year;
        let isbn = data.isbn;
        info!("{}", format!("Creating book record id: {id}"));

        Book {
            id,
            title,
            author,
            publication_year,
            isbn,
            created_at: created_at.clone(),
            updated_at: created_at,
        }
    }
}
