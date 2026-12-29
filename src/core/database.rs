use std::error::Error;

use rusqlite::Connection;

use crate::core::location::DATABASE_PATH;

pub fn setup_database() -> Result<(), Box<dyn Error>> {
  let connection = Connection::open(DATABASE_PATH.as_path())?;

  connection.execute(
    r#"CREATE TABLE IF NOT EXISTS songs (
      id INTEGER PRIMARY KEY AUTOINCREMENT,
      name VARCHAR(255),
      author VARCHAR(400)
    );"#,
    [],
  )?;

  Ok(())
}
