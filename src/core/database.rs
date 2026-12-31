use std::error::Error;

use rusqlite::Connection;

pub fn setup_database(connection: Connection) -> Result<Connection, Box<dyn Error>> {
  connection.execute_batch(
    r#"
    CREATE TABLE IF NOT EXISTS songs (
      id      INTEGER PRIMARY KEY AUTOINCREMENT,
      name    VARCHAR(255),
      author  VARCHAR(400),
      lyrics_id INTEGER
    );

    CREATE TABLE IF NOT EXISTS playlists (
      id      INTEGER PRIMARY KEY AUTOINCREMENT,
      name    VARCHAR(255)
    );
    "#,
  )?;

  Ok(connection)
}

pub fn load_entries(connection: Connection) -> Result<Connection, Box<dyn Error>> {
  Ok(connection)
}
