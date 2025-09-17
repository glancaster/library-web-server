use log::info;
use rusqlite::{Connection, Result};

pub fn connect() -> Result<Connection> {
    info!("Connecting to DB for potential table creation");
    let conn = Connection::open("library.db")?;

    conn.execute(
        "create table if not exists books (
             id integer primary key,
             title text not null,
             author text not null,
             pub_year integer not null,
             isbn text not null unique,
             created_at integer not null,
             updated_at integer not null
         )",
        (),
    )?;

    Ok(conn)
}
