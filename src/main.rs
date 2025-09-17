mod api;
mod db;
mod model;

use crate::api::{create_book, delete_book, list_books, read_book, update_book};

use std::error::Error;

use env_logger;
use log::info;

use axum::{
    Router,
    routing::{delete, get, post, put},
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    env_logger::init();
    info!("Starting Library API");

    db::connect()?;

    let app = Router::new()
        .route("/books", post(create_book))
        .route("/books", get(list_books))
        .route("/books/{id}", get(read_book))
        .route("/books/{id}", put(update_book))
        .route("/books/{id}", delete(delete_book));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await?;
    info!("Listening on 0.0.0.0 and port 3000");
    axum::serve(listener, app).await?;
    info!("Shutting Down");
    Ok(())
}
