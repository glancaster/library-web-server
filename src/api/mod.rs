use axum::extract::{self, Path};
use axum::http::StatusCode;
use axum::response;

use rusqlite::{Connection, Result, ToSql};

use serde_json::{Value, json};

use serde::Deserialize;

use chrono::format::SecondsFormat;
use chrono::{DateTime, Utc};

use crate::model::book::Book;

use log::{error, info, warn};

#[derive(Deserialize, Debug)]
pub struct CreateBook {
    pub title: String,
    pub author: String,
    pub pub_year: i32,
    pub isbn: String,
}

#[derive(Deserialize, Debug)]
pub struct UpdateBook {
    pub title: Option<String>,
    pub author: Option<String>,
    pub pub_year: Option<i32>,
    pub isbn: Option<String>,
}

pub async fn create_book(
    extract::Json(data): extract::Json<CreateBook>,
) -> Result<response::Json<Value>, StatusCode> {
    let datetime = Utc::now();
    info!("Received Request for Book Creation");

    let conn = match Connection::open("library.db") {
        Ok(conn) => conn,
        Err(_) => return Err(StatusCode::INTERNAL_SERVER_ERROR), // 500
    };

    let id: i32 = match conn.query_row("INSERT INTO books (title, author, pub_year, isbn, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?5) RETURNING id",
        [&data.title, &data.author, &data.pub_year.to_string(), &data.isbn, &datetime.to_string()],
        |row| row.get(0),
    ) {
        Ok(id) => id,
        Err(_) => return Err(StatusCode::BAD_REQUEST) // 400
    };

    let book = Book::new(data, datetime, id);
    Ok(response::Json(
        json!({ "status": "success", "data": { "book": book }}),
    ))
}

pub async fn read_book(Path(id): Path<i32>) -> Result<response::Json<Value>, StatusCode> {
    info!("Received Request for Book Read");
    let conn = match Connection::open("library.db") {
        Ok(conn) => conn,
        Err(_) => return Err(StatusCode::INTERNAL_SERVER_ERROR), // 500
    };

    let mut stmt = match conn.prepare(
        "SELECT title, author, pub_year, isbn, created_at, updated_at FROM books WHERE id = ?1",
    ) {
        Ok(stmt) => stmt,
        Err(_) => return Err(StatusCode::INTERNAL_SERVER_ERROR), // 500
    };
    let book = match stmt.query_one([&id], |row| {
        let c_at_str = row.get::<usize, String>(4).unwrap();
        let u_at_str = row.get::<usize, String>(5).unwrap();
        Ok(Book {
            id,
            title: row.get(0).unwrap(),
            author: row.get(1).unwrap(),
            publication_year: row.get(2).unwrap(),
            isbn: row.get(3).unwrap(),
            created_at: c_at_str.parse().unwrap(),
            updated_at: u_at_str.parse().unwrap(),
        })
    }) {
        Ok(book) => book,
        Err(_) => return Err(StatusCode::NOT_FOUND), // 404
    };

    Ok(response::Json(
        json!({ "status": "success", "data": { "book": book }}),
    ))
}

pub async fn update_book(
    Path(id): Path<i32>,
    extract::Json(data): extract::Json<UpdateBook>,
) -> Result<response::Json<Value>, StatusCode> {
    info!("Received Request for Book Update");
    let datetime = Utc::now();

    let mut sql_col = Vec::new();
    let mut values: Vec<&dyn ToSql> = Vec::new();
    let mut i = 1;

    if let Some(ref title) = data.title {
        sql_col.push(format!("title = ?{i}"));
        values.push(title);
        i += 1;
    }
    if let Some(ref author) = data.author {
        sql_col.push(format!("author = ?{i}"));
        values.push(author);
        i += 1;
    }
    if let Some(ref pub_year) = data.pub_year {
        sql_col.push(format!("pub_year = ?{i}"));
        values.push(pub_year);
        i += 1;
    }
    if let Some(ref isbn) = data.isbn {
        sql_col.push(format!("isbn = ?{i}"));
        values.push(isbn);
        i += 1;
    }

    if values.is_empty() {
        return Err(StatusCode::BAD_REQUEST);
    }

    let mut sql_str = String::from("UPDATE books SET ");
    sql_str.push_str(&sql_col.join(", "));
    sql_str.push_str(format!(" WHERE id = ?{i}").as_str());
    values.push(&id);

    let conn = match Connection::open("library.db") {
        Ok(conn) => conn,
        Err(_) => return Err(StatusCode::INTERNAL_SERVER_ERROR), // 500
    };
    dbg!(&data);
    dbg!(&sql_str);

    if conn.execute(&sql_str, &values[..]).is_err() {
        return Err(StatusCode::NOT_FOUND); // 404
    }

    Ok(response::Json(json!({ "status": "success", "data": {}})))
}

pub async fn delete_book(Path(id): Path<i32>) -> Result<response::Json<Value>, StatusCode> {
    info!("Received Request for Book Deletion");
    let conn = match Connection::open("library.db") {
        Ok(conn) => conn,
        Err(_) => return Err(StatusCode::INTERNAL_SERVER_ERROR), // 500
    };

    if conn
        .execute("DELETE FROM books WHERE id = ?1", [id])
        .is_err()
    {
        return Err(StatusCode::NOT_FOUND); // 404
    }

    Ok(response::Json(json!({ "status": "success", "data": {}})))
}

pub async fn list_books() -> Result<response::Json<Value>, StatusCode> {
    info!("Received Request for Listing all Books");
    let conn = match Connection::open("library.db") {
        Ok(conn) => conn,
        Err(_) => return Err(StatusCode::INTERNAL_SERVER_ERROR), // 500
    };

    let mut stmt = match conn
        .prepare("SELECT id, title, author, pub_year, isbn, created_at, updated_at FROM books")
    {
        Ok(stmt) => stmt,
        Err(_) => return Err(StatusCode::INTERNAL_SERVER_ERROR), // 500
    };
    let books_iter = match stmt.query_map([], |row| {
        let c_at_str = row.get::<usize, String>(5).unwrap();
        let u_at_str = row.get::<usize, String>(6).unwrap();
        Ok(Book {
            id: row.get(0).unwrap(),
            title: row.get(1).unwrap(),
            author: row.get(2).unwrap(),
            publication_year: row.get(3).unwrap(),
            isbn: row.get(4).unwrap(),
            created_at: c_at_str.parse().unwrap(),
            updated_at: u_at_str.parse().unwrap(),
        })
    }) {
        Ok(books_iter) => books_iter,
        Err(_) => return Err(StatusCode::NOT_FOUND), // 404
    };

    let mut books = Vec::new();
    for book in books_iter {
        books.push(book.unwrap());
    }

    Ok(response::Json(
        json!({ "status": "success", "data": { "book": books }}),
    ))
}
