use std::{
  collections::HashMap,
  sync::{Arc, Mutex},
};

use serde::{Deserialize, Serialize};

use crate::core::playlist::Playlist;

#[derive(Serialize, Deserialize)]
pub struct Song {
  id: i32,
  name: Arc<str>,
  author: Arc<str>,
  #[serde(skip)]
  playlists: HashMap<i32, Arc<Mutex<Playlist>>>,
  lyrics_id: u32,
}

impl Song {
  pub fn id(&self) -> i32 {
    self.id
  }

  pub fn set_name(&mut self, name: Arc<str>) {
    self.name = name;
  }

  pub fn set_name_string(&mut self, name: String) {
    self.set_name(Arc::from(name));
  }

  pub fn set_author(&mut self, author: Arc<str>) {
    self.author = author;
  }

  pub fn set_author_string(&mut self, author: String) {
    self.set_author(Arc::from(author));
  }

  pub fn add_to_playlist(&mut self, playlist: Arc<Mutex<Playlist>>) {
    let id = playlist.lock().unwrap().id();
    self.playlists.insert(id, playlist);
  }

  pub fn link(playlist: Arc<Mutex<Playlist>>, song: Arc<Mutex<Song>>) {
    Playlist::link(playlist, song)
  }

  pub fn lyrics_id(&self) -> u32 {
    self.lyrics_id
  }
}
