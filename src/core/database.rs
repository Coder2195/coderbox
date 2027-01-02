use std::{
  error::Error,
  sync::{Arc, Mutex},
};

use rusqlite::Connection;

use crate::core::{
  playlist::{PLAYLISTS, Playlist},
  song::{SONGS, Song},
};

pub fn setup_database(connection: &Connection) -> Result<(), Box<dyn Error>> {
  connection.execute_batch(
    r#"
    CREATE TABLE IF NOT EXISTS songs (
      id          INTEGER PRIMARY KEY AUTOINCREMENT,
      name        VARCHAR(255) NOT NULL,
      author      VARCHAR(400) NOT NULL,
      youtube_id  VARCHAR(20) UNIQUE NOT NULL
    );

    CREATE TABLE IF NOT EXISTS playlists (
      id      INTEGER PRIMARY KEY AUTOINCREMENT,
      name    VARCHAR(255) NOT NULL
    );

    CREATE TABLE IF NOT EXISTS playlist_song_links (
      playlist_id     INTEGER NOT NULL REFERENCES playlists(id) ON UPDATE CASCADE ON DELETE CASCADE,
      song_id         INTEGER NOT NULL REFERENCES songs(id) ON UPDATE CASCADE ON DELETE CASCADE, 
      playlist_order  INTEGER NOT NULL,
      PRIMARY KEY(playlist_id, song_id)
    );
    "#,
  )?;

  Ok(())
}

pub fn load_entries(connection: &Connection) -> Result<(), Box<dyn Error>> {
  let mut stmt = connection.prepare("SELECT id, name, author, youtube_id FROM songs;")?;

  let songs = stmt.query_map([], |row| {
    Ok(Song::new(
      row.get(0)?,
      row.get(1)?,
      row.get(2)?,
      row.get(3)?,
    ))
  })?;

  let mut songs_lock = SONGS.lock().unwrap();
  for song in songs {
    let song = song?;

    songs_lock.insert(song.id(), Arc::new(Mutex::new(song)));
  }

  let mut stmt = connection.prepare("SELECT id, name FROM playlists ORDER BY id ASC;")?;
  let playlists = stmt.query_map([], |row| Ok(Playlist::new(row.get(0)?, row.get(1)?)))?;
  let mut stmt = connection
    .prepare("SELECT playlist_id, song_id FROM playlist_song_links ORDER BY playlist_id ASC, playlist_order ASC;")?;
  let mut links = stmt
    .query_map([], |row| Ok::<(i32, i32), _>((row.get(0)?, row.get(1)?)))?
    .peekable();

  let mut playlist_lock = PLAYLISTS.lock().unwrap();
  let mut last_value = links.next().map(|s| s.expect("No issues with parsing"));

  for playlist in playlists {
    let mut playlist = playlist?;
    let id = playlist.id();

    while let Some(last_result) = last_value
      && id == last_result.0
    {
      playlist.add_song(songs_lock.get(&(last_result.1.clone())).unwrap().clone());
      last_value = links.next().map(|s| s.expect("No issues with parsing"));
    }
    // todo: test if this actually works

    playlist_lock.insert(id, Arc::new(Mutex::new(playlist)));
  }

  Ok(())
}
