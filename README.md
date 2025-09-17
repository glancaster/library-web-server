# Library Web Server

A RESTful web server in Rust that manages a collection of books.

## Technical Stack 
- Axum
- SQLite

## Setup

1. Install Rust from the [Offical Website] (https://www.rust-lang.org/tools/install)
2. Clone this repository 
3. Run `cargo build` to install the dependencies
4. Run `cargo run` to serve the Library API Service

## API Documentation

- Create a book (POST /books)  
    Required Json Format
    ```
    {
        title : string,
        author : string,
        pub_year : i32,
        isbn : string,
    }
    ```
    Curl Example 
    ```
    curl -X POST localhost:3000/books -H "Content-Type: application/json"
        -d '{
            "title":"Rust Programming Language", 
            "author":"Steve Klabnik", 
            "pub_year":2019, 
            "isbn":"9781593278281"
            }'
    ```
    Response
    ```
    {
    "data":{
        "book":{
            "id":6,
            "title":"Rust Programming Language",
            "author":"Steve Klabnik",
            "publication_year":2019,
            "isbn":"9781593278281",
            "created_at":"2025-09-17T18:52:38.059434Z",
            "updated_at":"2025-09-17T18:52:38.059434Z"
            }
        },
    "status":"success"
    }
    ```

- List all books (GET /books)  
    Curl Example 
    ```
    curl -X GET localhost:3000/books 
    ```
    Response
    ```
    {
    "data":{
        "book":[{
            "id":6,
            "title":"Rust Programming Language",
            "author":"Steve Klabnik",
            "publication_year":2019,
            "isbn":"9781593278281",
            "created_at":"2025-09-17T18:52:38.059434Z",
            "updated_at":"2025-09-17T18:52:38.059434Z"
            },
            {
            "id":7,
            "title":"Rust Standard Library Cookbook",
            "author":"Jan Hohenheim",
            "publication_year":2018,
            "isbn":"9781593278282",
            "created_at":"2025-09-17T18:52:38.059434Z",
            "updated_at":"2025-09-17T18:52:38.059434Z"
            }],

        },
    "status":"success"
    }
    ```
    
- Get book by ID (GET /books/{id})  
    Curl Example 
    ```
    curl -X GET localhost:3000/books/1 
    ```
    Response
    ```
    {
    "data":{
        "book":{
            "id":1,
            "title":"Rust Programming Language",
            "author":"Steve Klabnik",
            "publication_year":2019,
            "isbn":"9781593278281",
            "created_at":"2025-09-17T18:52:38.059434Z",
            "updated_at":"2025-09-17T18:52:38.059434Z"
            }
        },
    "status":"success"
    }
    ```

- Update book details (PUT /books/{id})  
    Json Format/ Available Fields
    You should pass at least one of these fields to update the book record. 
    ```
    {
        title : string,
        author : string,
        pub_year : i32,
        isbn : string,
    }
    ```
    Curl Example 
    ```
    curl -X PUT localhost:3000/books/1 -H "Content-Type: application/json"
        -d '{
            "title":"Rust for Rustaceans", 
            "pub_year":2021, 
            }'
    ```
- Delete a book (DELETE /books/{id})
    Curl Example 
    ```
    curl -X DELETE localhost:3000/books/1
    ```



## Design Decisions and Trade-offs

- Choosing Axum over Actix-Web due to its simplier API which helps with readability and maintainability. Its recommended to use Axum unless high-performance is needed. 
- Choosing Sqlite since its simple to setup and go. Transition over to Postgres/ MongoDB for scale. 
- Filtering duplicates by the isbn field that's controlled by the database. 

## Future Improvements
- Split the books table by the author so each author has unique id
- Custom Error Handling
- Pagination for the list endpoint
- Search functionality 
- Unit and Integration Tests 
- Basic Authentication
- API documentation with a SSG
- Rate Limiting
- CI/CD Pipeline
- Docker Pipeline

